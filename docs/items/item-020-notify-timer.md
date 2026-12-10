# Item 020: `orq run` takes round caps, a merge-wait limit and a notify program as flags (0.1 Pilot)

Status: draft by Claude for the RED, revised after four reviews (contract, testability, interface, failure). Victor delegated the delivery of the 0.1 items (2026-12-06). So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the caps, the merge-wait limit and the notify program are flags of `orq run`, not a file. No `.orq.toml`, no `[orq]` table in `.shipcraft.toml`, no file under the common dir. A fix session cannot change a flag; it can change any file of its checkout (fact 1).
- choice 2: `--ci-cap=<n>` and `--review-cap=<n>` take 1 to 5. The default stays 2 and 2. Cap `n` means: the `n`th failure in a row (CI) or the `n`th Blocking review stops the item, so a reason gets at most `n - 1` fix sessions. At cap 1 the texts say `1 failure` and `1 review`.
- choice 3: the journal records no cap. A rerun judges the journal's rounds by its own caps. A higher cap on a rerun after a cap refusal starts the next fix session: this is the 0.1 way out of `Waiting`, by a person's explicit flag. When the replay alone reaches a lower cap, orq reads no status and returns a new refusal built from the journal's count. A plain rerun after a `--ci-cap=1` stop uses cap 2 and spends a fix session.
- choice 4: "notify" is a program a person names with `--notify=<absolute path>`. orq runs it with five fixed arguments (event, item, PR number, PR url, head), no stdin, no stdout, no stderr, without the `GH_*`, `GITHUB_*` and `SHIPCRAFT_*` variables, for at most 10 s. Its failure prints one line and never changes the run's result. There is no default program, and orq never calls `osascript` itself. orq refuses a program inside the project or inside `<project>.orq`, where a session of the run could rewrite it.
- choice 5: orq notifies at four events, named `ci-cap`, `review-cap`, `merge-wait` and `merge-timeout`: a cap, the start of the merge wait, and the merge-wait limit. Never on other refusals, never on a signal. A rerun notifies again.
- choice 6: `--merge-wait=<minutes>` (0 to 10080) ends the merge wait with a three-line refusal and exit 1 when the PR stayed open at the judged head that long. It is off by default, as today. "No activity" is what the wait already reads: no merge, no close, no new head. orq reads no statuses during the wait.
- choice 7: signals and resume stay as items 008, 009, 013 and 015 made them. On a signal, orq also kills a running notify program's process group before it exits.
- choice 8: additive only. The core gains a port `Notifier` and three optional `FixPorts` builders. The notifier is a new adapter crate, `orq-adapter-notify` (ADR-004: one adapter crate per outside system; ADR-009: an external call is a typed action of the orchestrator). Unlike items 018 and 019, the RED commit adds a crate's stub, its line in `architecture/blueprint.toml` and its `Cargo.lock` entry.
- choice 9: each flag is `--name=value`, at most once. A bad value is a usage error with today's usage line, which does not change.
- choice 10: the journal does not change. No locked test changes.
The file is `docs/items/item-020-notify-timer.md`, so the branch is `item/020-notify-timer`.

From the roadmap's idea "Reactions to PR, CI and review with a round cap" (Goal G1: "Round caps configurable; past the cap, stop and notify" and "Independent timer for a PR with no activity"), spec-01 ("Past the round cap, the item becomes waiting for a person"), spec-04 (exit codes, three-line refusals), ADR-001 (code owns timers; state comes from facts), ADR-004 (ports, notifications among them), ADR-009 and its amendment (external calls are typed actions; "With the setting off, merge waits for Victor's click and never expires into approval"; automatic merge is off in this project, item 009 choice 9), item 009 (the merge wait, choice 10), item 013 (resume), item 015 (choice 11: the caps are the constants 2 and 2; its Limits: "A later item makes them configurable, outside `.shipcraft.toml` or in it once a lock-free way exists." and "A later item may add an optional builder such as `with_caps`."), item 016 (the replay) and items 017 and 018 (flags read like `--dry-run`). Items 001 to 018 were on main at 14be176, where most code facts were read. Item 019 (`orq report`) merged as 751f80e while this draft was written; it changed `main.rs` (a `report` command with its own usage line), and the code lines cited here did not move (fact 9). This item branches from main after item 019. Nothing here depends on item 019.

Today the caps are the constants 2 and 2. Past a cap, orq prints the cap refusal and exits 1, and nobody hears of it until someone reads the terminal. The merge wait polls `gh` every 30 s with no deadline, so an `orq run` can sit there for hours or days. This item makes the caps flags, adds an optional limit to the merge wait, and adds an optional program that orq runs when a person is needed.

## Discovery card

- Problem:
  - An item that needs one more fix round stops at cap 2, and a person cannot raise it without a new orq.
  - A cap refusal or a ready PR reaches no one who is away from the terminal.
  - The merge wait has no deadline. A forgotten PR keeps an `orq run`, its run lock and its worktree busy.
- Success signal: in a temporary git repository with fake `shipcraft`, `codex`, `claude` and `gh`:
  - `orq run <P> 002 --ci-cap=1 --notify=<S>` stops at the first CI failure with `orq: ci failed at <g>: … (round 1 of 1)`, `orq: notified: ci-cap` and the CI cap refusal `… (1 failure in a row)`. `<S>` received `ci-cap 002 13 <url> <g>`. The same command without the flags then starts `ci round 1 of 2`.
  - `orq run <P> 002 --merge-wait=0 --notify=<S>` exits 1 at the first read of an open PR with `orq refused: PR #13 was not merged within 0 min`, never sleeps, and `<S>` received `merge-wait …` then `merge-timeout …`.
  - Without the new flags, every line, call, row and exit is as today.
- Out of this item:
  - `orq answer`, `orq pending`, and a journal row for the cap or for a person's decision (item 015's Limits);
  - a config file, per project or per machine (0.2's "Limits per project" may add one);
  - reading statuses, comments or reviews during the merge wait;
  - a notification on other refusals, on signals or on success;
  - a built-in macOS, mail or chat notification;
  - changing item 009's, item 015's or item 013's texts that locked cases assert.
- Process:
  - This item is delivered by `orq run` (the flags do not exist before the GREEN). The RED session writes the new test files and the stubs, including the new crate `crates/orq-adapter-notify` (its `Cargo.toml`, a stub `src/lib.rs` and its test file), the crate's name in `architecture/blueprint.toml`'s adapters list and the new `Cargo.lock` entry (fact 12). Without the blueprint line the locked `orq-arch` test fails. It may stop without committing: orq then runs `shipcraft red` and commits `test: RED for item 020` (item 006, steps 16 and 17). If the RED does commit, the commit holds the tests, the stubs, the blueprint line, `Cargo.lock` and the lock together.
  - No crates.io dependency is added. The GREEN adds `orq-adapter-notify` to `orq-cli`'s dependencies, so `Cargo.lock` changes once more in the GREEN commit (one line in `orq-cli`'s entry).

## Measured for this item

Checked on 2026-12-07 (UTC) on macOS 27.2.1 with git 2.54.0 and shipcraft 2.97.0. Facts 1 and 2 ran in a throwaway repository with no remote under the session's scratch folder, deleted afterwards; a reviewer ran fact 1 again (lock `fc2d2e11a927`) and got the same result. Facts 12 and 15 ran in a scratch copy of the tracked files with its own target folder, deleted afterwards. Nothing ran in the real checkout. No real agent and no real `gh` ran.

1. A committed config file and an open lock. Repository made with `shipcraft init --lang other --command 'sh run.sh {junit}' --glob 'tests/**'`, a runner that writes a failing JUnit case, and `shipcraft red` (lock `c97e67bb01de.json`, format 5):
   - The lock's `files` are `.shipcraft.toml` and the test file only.
   - A new file `.orq.toml` was committed with the lock open: the hook printed `shipcraft: locked cases still fail; lock .shipcraft/locks/c97e67bb01de.json stays open.` and the commit exists. A second commit that changed `.orq.toml` was allowed too. `shipcraft status` said nothing about it.
   - An `[orq]` table appended to `.shipcraft.toml` with the lock open was refused: `shipcraft refused: .shipcraft.toml changed in the index with lock .shipcraft/locks/c97e67bb01de.json open`, `Why: the config decides how the suite runs; changing it during GREEN changes the judge mid-game`.
   - So Shipcraft neither hashes nor refuses a new committed file. A GREEN or a fix session may change it, and the hook does not stop it.
2. Notification tools on this Mac:
   - `/usr/bin/osascript` exists. `terminal-notifier` is not installed.
   - `osascript -e 'display notification "…" with title "orq"' </dev/null` exited 0 in 0.118 s.
   - `osascript -e 'on run argv' -e 'display notification (item 2 of argv) with title "orq"' -e 'end run' cap 'text with "quotes" & $(no)'` exited 0: text passed as an argument needs no quoting rules.
3. The caps (read):
   - `const CAPS: Caps = Caps { ci: 2, review: 2 }` (`crates/orq-core/src/lib.rs` 220) is the only source. It is used by every `Item::tracked` call (`lib.rs` 1379, `pr/item.rs` 186, `pr/journaled/resumable.rs` 220), by `PrStage::round` and `PrStage::cap` (`pr.rs` 763 to 814: the round line and the refusal's `(<cap> failures in a row)`), and by the fix hook (`resumable/fixes.rs` 256 to 286: the `fix started` line, `FixPrompt` and the pack's `round <r> of <cap>`). These sites are private functions.
   - `after_failure(count, cap)` gives `Waiting` when `count >= cap`. So cap 2 allows one fix session per reason in a row, and caps 0 and 1 both stop at the first failure (the locked `zero_ci_cap_waits_on_first_failure` in `item_rounds.rs`).
   - `Caps` and its `u8` fields are public. `Rounds { ci_failures, review }` and the state machine stay as they are.
4. The replay with other caps (read, `resumable/fixes.rs` 65 to 110, `pr.rs` 360 to 366, and `Item::report`):
   - `Judge::found` replays the fix rows (`rows.fixes().replay(tracked, head)`), then reports the head, prints `orq: pr #<n> <url> at <h>`, and only then reads the statuses.
   - The replay feeds each fix row's head and failure into the tracked item, judged by its caps. When the replay alone reaches a cap, the item is `Waiting` before any status is read. `Item::report` then ignores every report. Today, a live failure would still reach `PrStage::round` and refuse with the live reason's count, which can be the other reason at `round 0 of 2`; a live pass would go on to the wait.
   - Item 015 choice 13's same-head rule is checked later, in the fix hook's round.
5. The merge wait (read, `pr.rs` 884 to 969):
   - It reads only `Hosting::pull_request_number`: state, head and merge commit. No status is read.
   - It ends at a merge at the judged head (done), a merge at another head, a close, or a new head (each a refusal), or after 5 failed reads in a row.
   - Open at the judged head, and merged with no merge commit yet, both sleep `POLL` (30 s, `crates/orq-cli/src/main.rs`) and read again, with no deadline.
   - The resume path (`pr.rs` 677) also enters the wait for a PR merged at HEAD with no merge commit yet.
   - Its Next line still says `orq run does not resume` (item 009). Item 013 made a rerun resume the wait. Locked cases assert that text.
6. Time:
   - `Clock` has only `sleep`. `WallClock::now` is in `JournalPorts` (`wall`), and `run_with_fixes` reaches it through `ResumePorts`. `Timestamp::from_unix_millis` and `Timestamp::unix_millis` exist (`journal.rs` 57 and 62).
   - orq-cli's `SystemClock` gives `SystemTime::now()`. Not measured: whether `thread::sleep` on macOS counts the time the machine sleeps. Counting sleeps also misses the time spent in `gh` and in a notify program.
   - The core fakes (`run_with_fixes.rs`, `replay_same_head.rs` 548) log `journal:now` and return `t(n)` = `Timestamp::from_unix_millis(1796565787119 + n)`. Their `Clock` asserts a 30 s sleep and logs `sleep`. Locked cases compare whole call logs, so a `now` call in the wait would break them if it ran by default.
7. How the binary's tests reach the merge wait (read, `crates/orq-cli/tests/run_pr.rs` 155 to 290): the fake `gh` answers the second `pr view` from `pr-view-13-merged.json`, or, in mode `wait-signal`, from `pr-view-13-open-made.json`, after which orq sleeps 30 s and the test signals it. A third `pr view` exits 97. No binary test waits 30 s for a second read. `Case::clean_command` sets the child's stdin to null; a test may set it again on the `Command`. `Case::new` canonicalizes the case root; the project is `<root>/project with spaces`.
8. The command line (read, `main.rs`): `--dry-run`, `--worktree` and `--pack` are bare words; any other argument that starts with `-` is a usage error; every other argument is positional. So a flag with a value must hold it after `=`.
9. Usage asserts: the exact line `orq: usage: orq run <project> <item> [--dry-run] | orq --version` in `crates/orq-cli/tests/run_red.rs` 227, `run_worktree.rs` 730, `run_pack.rs` 598 and item 019's `report.rs` 373 (a control there); the prefix `orq: usage:` with exit 2 in `run_dry_run.rs` 226 and `short_flags.rs` 99 (`-h`, `-x`, `-`). Item 019 adds `orq: usage: orq report <project> [<item>] [--json]`; its tests never pass this item's flags. At 751f80e, `CAPS` is still at `lib.rs` 220 and the exact asserts at the same lines.
10. The watcher (read, `main.rs` `follow` and `watch_signals` 155 to 204): `follow` keeps state for lines that start `orq: branch `, `orq: resuming item `, `orq: shipcraft pr started: `, `orq: fix started: `, `orq: fix committed at `, `orq: pr #` and `orq: worktree `. `fix_head` takes the head after the last ` at `, so a cap other than 2 parses. A line `orq: notified: …` or `orq: notify failed: …` matches none. On a signal, `watch_signals` calls `agents.stop_session()`, ends the open attempt, writes the refusal and calls `std::process::exit`.
11. Process handling (read, `crates/orq-adapter-agent/src/lib.rs`): sessions start with `process_group(0)` and null stdin, and are killed with `/bin/kill -s KILL -- -<pgid>` (unsafe code is forbidden, so no `libc::kill`). `child_environment` drops `SHIPCRAFT_*`. Codex sessions run with `-s workspace-write -C <dir>` and Claude sessions with `--permission-mode auto`, so a session can write its checkout and more.
12. A new crate. In the scratch copy, a crate `crates/orq-adapter-notify` (depending on `orq-core` only) joined the workspace (`members = ["crates/*"]`). `Cargo.lock` gained one 7-line package entry and nothing else. The locked `every_crate_follows_the_blueprint` (`crates/orq-arch/tests/blueprint.rs`) failed with `crate \`orq-adapter-notify\` is in 0 layers`, and passed once the name was added to `[layers.adapters] crates`. The adapters layer has no `external` limit. Every crate inherits `unsafe_code = "forbid"` only through `[lints] workspace = true` (as `crates/orq-adapter-git/Cargo.toml`). The test runner (`scripts/test-junit.sh`, `cargo nextest run --workspace`) and `test_globs = ["crates/*/tests/**"]` cover the new crate's tests.
13. A config file would need a reader: `toml` 0.8 is in `Cargo.lock` as a dependency of `orq-adapter-shipcraft` and `orq-arch`. A file on the item's branch changed after the lock closed is a commit after the lock closed, which item 013's rule (d2) refuses on resume (item 018 choice 10 met the same rule).
14. Resume (read, item 013 choice 9, `pr.rs` 637 to 692): a rerun on an item whose PR is merged at HEAD prints `orq: merged <m>` and `orq: done: item <id>` and exits 0. An open PR at HEAD is judged again (its statuses read, no session) and then waited on.
15. This file, saved as `docs/items/item-020-notify-timer.md` in a scratch folder and loaded through `ItemFiles::load("020")` (a scratch program against 751f80e's `orq-core` and `orq-adapter-item-files`), gave id `020`, lane `Behavior`, the title of this file's first line, and a frozen interface of 6924 bytes that starts with this file's Frozen interface code block.
16. The replay at caps 2 and 2 (read, every locked case with fix rows: `replay_same_head.rs`, `run_with_fixes.rs` criterion 14, `run_fix.rs`): none of them has two counted rows for one reason, and none reaches `Waiting` from the replay alone. At caps 2 and 2, the round that reaches a cap writes no row, so rows that orq wrote count at most 1 per reason. Only a run with a cap above 2 can write the rows that make the replay alone reach a lower cap.
17. `ItemFiles::id_of` (read, `crates/orq-adapter-item-files/src/lib.rs` 58 to 69) takes the part of the file name between `item-` and the next `-`. Git accepts `$`, `;`, `(`, `)` and a backquote in a branch name, so an item id may hold shell characters.

## Choices

1. Flags, not a file. `--ci-cap=<n>`, `--review-cap=<n>`, `--merge-wait=<minutes>` and `--notify=<path>` on `orq run`. Reasons:
   - A fix session runs in the checkout and can write any file there, committed or not, and under `.git` unless a sandbox stops it. A cap or a notify program read from a file it can write would let the session raise its own cap or choose a program orq runs (ADR-009: external calls stay out of a worker's reach). It cannot change orq's arguments. The same reason makes orq refuse a notify program inside the project or `<project>.orq` (choice 4).
   - A committed `.orq.toml` is not protected by Shipcraft (fact 1). A change to it on the item's branch after the lock closed stops the resume (fact 13). With `--worktree`, `W` holds only tracked files, so an untracked file of the project is not there.
   - `<common dir>/orq/config.toml` would be shared by worktrees and untracked, but it needs a reader, a format and its own tests, and it leaves no trace in the command a person or an orchestrating session ran.
   - The flags are read like `--pack` (fact 8). The usage line stays (fact 9).
   - Cost: a person repeats the flags on each run. A rerun without them uses the defaults (choice 3).

   Rejected: an `[orq]` table in `.shipcraft.toml` (refused with a lock open, fact 1); environment variables (they leak into the locked tests, item 017 fact 16).
2. The caps.
   - Cap `n` keeps item 002's meaning: the `n`th CI failure in a row, or the `n`th Blocking review, makes the item `Waiting`. So a reason gets at most `n - 1` fix sessions in a row. `--ci-cap=1` stops at the first failure, as item 009 did, but with the cap refusal.
   - Bounds 1 to 5. 0 would behave as 1 (fact 3), so it is refused to keep one spelling. Above 5 is refused: each round runs a full local CI, a paid review (item 009 measured 58k to 85k tokens) and a paid fix session, and four fix sessions in a row on one reason means the fix does not converge.
   - The default is `DEFAULT_CAPS` = 2 and 2, today's constant, so every locked case keeps its texts.
   - The texts take the run's caps: the round line `(round <r> of <cap>)`, the `fix started` line, the fix prompt and pack, and the refusal. The refusal says `(1 failure in a row)` and `(1 review with Blocking findings)` at cap 1, else `(<cap> failures in a row)` and `(<cap> reviews with Blocking findings)`. The refusal's Why and Next lines are unchanged (locked).
   - In the core, `FixPorts::with_caps(caps)` takes any `Caps`. Bounds are the command line's. A core caller that passes 0 gets 0 in the texts (Limits).
3. Caps change between runs. The journal holds fix rows, never the cap (item 015 choice 12). A run judges the replayed rows by its own caps.
   - A higher cap after a cap refusal: the round that reached the old cap wrote no row, so the rerun counts the earlier fix rows, judges the live head again and starts the next fix session (`round 2 of 3`). This is the 0.1 way out of `Waiting`. A person chooses it by the flag. Item 015 choice 13's same-head rule still applies: after a `refused` or `failed` fix at that head, the rerun refuses as today.
   - A lower cap that the replay alone reaches (fact 4): right after the line `orq: pr #<n> <url> at <h>`, before any status read, orq sends the cap notice and returns the replay cap refusal (Behavior) of the reason whose count reached its cap, CI first, with the journal's count. It reads no status, so a PR that turned green is refused too. This also happens on a rerun without the flag after a run with a cap above 2 wrote two or more fix rows for one reason, for example after that run's merge wait was interrupted or reached `--merge-wait` (Limits). This replaces today's path, where a live failure of the other reason would print `(round 0 of 2)` and name a cap that was not reached (ADR-001: refusals come from facts). At caps 2 and 2 the replay alone never reaches a cap (fact 16), so no locked case meets this path.
   - A rerun without the flags uses 2 and 2. A plain rerun after a `--ci-cap=1` stop therefore starts a paid fix session (criterion 19 (b)). To keep the stop, rerun with the same flags.

   Rejected: a cap key in the start row (no code reads it, and a person's new flag should win); reading the statuses past a replayed cap (it gives the false text above).
4. Notify is a program, run with fixed arguments.
   - `--notify=<path>`: an absolute path to an executable regular file. orq checks it before anything else of the run, and refuses with three lines when it cannot run it, so a typo is caught before a paid session. orq runs the canonical path it checked (links resolved once), never the given text again.
   - orq refuses a program whose canonical path is inside the canonical project folder or inside `<project>.orq` (item 017's worktree base). An agent session of the run can write there (fact 11), and orq would run what it wrote with orq's rights. Other folders a session can write (`TMPDIR`, `/tmp`) are not refused: the tests and the live check keep their scripts under `/private/tmp` (Limits).
   - orq runs it as `<program> <event> <item> <pr number> <pr url> <head>`, with stdin, stdout and stderr all `/dev/null`, in its own process group, in the folder `/`, with orq's environment minus `GH_*`, `GITHUB_*` and `SHIPCRAFT_*` (a notify program needs no GitHub token and no Shipcraft setting; agent sessions drop `SHIPCRAFT_*` too, fact 11), for at most `NOTIFY_TIMEOUT` (10 s). Past that, orq kills its process group. Locked cases compare orq's stdout byte for byte, so the program's output never reaches it.
   - The arguments are a closed vocabulary: an event word; the item id, the part of the item file's name that git accepted in the branch name (fact 17: no space, control character, `-` or `/`, but it may hold shell characters such as `$`, `;` or a backquote); the PR's number; its url; and a commit id. orq drops control characters from the item and the url. No status description, review text, log or refusal text is passed, so no secret is.
   - Every argument is one argv entry, never passed through a shell. A program must treat its arguments as data (quote `"$2"`, never `eval` it). Later versions may append arguments after the fifth; a program must ignore arguments it does not know.
   - A failure (cannot start, non-zero exit, a signal, the timeout) prints `orq: notify failed: <why>` and changes nothing else: the run's result, exit code and refusal are the same as with a program that succeeded.
   - No template and no shell: an argument template on one flag needs quoting rules, and a shell would run whatever the text holds.
   - No default program. Tests and CI must not pop desktop notifications, and orq does not know what a person reads. The spec-04 line shows a macOS example with `osascript` (fact 2), which a person puts in their own script.
5. When orq notifies, in one closed set (`NoticeKind`):
   - `ci-cap` and `review-cap`: the item reached that cap and is `Waiting` (spec-01: "the item becomes waiting for a person"; the roadmap: "stop and notify"). Right before the cap refusal or the replay cap refusal.
   - `merge-wait`: the merge wait starts. With automatic merge off (ADR-009 amendment), the merge waits for Victor's click, so a ready PR needs a person. This fires on every item that reaches the wait, and on every rerun that resumes it. It is an explicit choice: without `--notify`, nothing changes.
   - `merge-timeout`: the merge-wait limit passed (choice 6). Right before its refusal.
   - The names say what they are: `merge` alone could read as "merged", and `timeout` could be read as the session timeout.
   - Not on other refusals: they end the run with exit 1 and three lines on stderr, read by whoever started orq, and many are a person's own mistake at the start. Not on a signal: the person sent it. Not on done.
   - A rerun at the cap notifies again, once per run.
6. The merge-wait limit.
   - "No activity" is what the wait reads (fact 5): the PR stays open at the judged head, with no merge, no close and no new head. A merge, a close and a new head already end the wait. orq does not add a status read to each poll: Shipcraft publishes statuses through `shipcraft pr`, which makes a new head; comments and reviews by people are not read (Limits).
   - The limit is whole minutes (`with_merge_wait(minutes)`), the unit of the flag and of the texts.
   - The time is wall time (`WallClock`), from the wait's start in this run to each read that finds the PR open at the judged head. A count of sleeps would miss the time in `gh` and in the notify program, and maybe a laptop's sleep (fact 6, not measured). Only a read that returns the PR open at the judged head checks the deadline: a failed read and a "merged, no merge commit yet" read sleep as today.
   - At the deadline (elapsed time equal to the limit or more): the `merge-timeout` notice, then a three-line refusal, exit 1 (spec-04 has no other code for a stop with a reason). The PR stays open; orq never merges, and the wait never turns into an approval (ADR-009). The Next line says that a rerun after the merge ends the item (fact 14), and that waiting longer needs a larger limit or none.
   - Off by default: today's wait, with no `now` call (fact 6). `--merge-wait=0` reads the PR once and stops when it is open: a run that hands the merge to a person and frees the run lock at once. The upper bound is 10080 (one week); for longer, leave the flag out.
   - A rerun starts a new timer. No row records the wait's start (item 012 choice 8: the PR stage writes no row).
7. Signals and resume.
   - Signals are item 008's and item 009's: during the wait, the watcher writes `interrupted_pr_refusal` and exits 128 + n. No notice is sent for a signal.
   - The notify program runs on the main thread, in its own process group, so the terminal's Ctrl-C does not reach it. orq-cli's watcher calls `CommandNotifier::stop` right after `agents.stop_session()`: it kills a running program's process group, so no notify program outlives orq.
   - Resume is item 013's and item 015's, unchanged. Flags are not stored, so a rerun uses only the flags it is given.
8. Ports and crates (ADR-003, ADR-004, ADR-009):
   - in orq-core: the plain types `NoticeKind` and `Notice`, the port `Notifier` (one method), the constant `DEFAULT_CAPS`, and three optional builders on `FixPorts`: `with_caps`, `with_merge_wait` and `with_notifier`. `FixPorts` "never gains a required argument" (item 015), and item 018 added `with_packs` the same way. The private `CAPS` may go: `DEFAULT_CAPS` and the run's caps replace it at its uses (fact 3). `PrPorts`, `JournalPorts` and `ResumePorts` do not grow.
   - The GREEN may route the run's caps, limit and notifier to `PrStage` and the wait through the private fix hook (`Rows`, `pr/journaled.rs` 460), as `fixes()` and `pack()` do. Then `run_pr`, `run_item`, `run_journaled` and `run_resumable` build the wait exactly as today.
   - the limit uses `JournalPorts`'s `WallClock`, which `run_with_fixes` already has (fact 6). `Clock` does not change.
   - a new adapter crate `orq-adapter-notify` with `CommandNotifier`, the one implementation of `Notifier`. ADR-004 lists notifications among its ports ("Ports for: … CI, notifications, store and clock"), and the blueprint's adapters comment says one crate per outside system, named `orq-adapter-<port or tool>`. It is not `orq-adapter-agent`: that crate runs agent sessions, writes session files and parses agent output. The cost is one crate, one blueprint line and one `Cargo.lock` entry (fact 12), with no crates.io dependency. The PR names ADR-004 for the blueprint change.
   - orq-cli reads the flags and builds `CommandNotifier`. Only `run_with_fixes` gets the settings (`orq run` calls only that). `run_pr`, `run_item`, `run_journaled` and `run_resumable` keep the constant caps and no limit.
9. The flags' form: `--name=value`, each at most once, checked before anything runs. The value is everything after the first `=`. A missing, empty, out-of-range or repeated value is a usage error with today's usage line (choice 1, fact 9). With `--dry-run` the values are checked and then ignored, as `--pack` is, and the notify program is not checked.
10. The journal does not change: no key, no row. Item 019's report and every locked journal case see the same rows.

## Behavior

### Types (`orq-core`, pure)

- `DEFAULT_CAPS` is `Caps { ci: 2, review: 2 }`.
- `NoticeKind::name()`: `CiCap` is `ci-cap`, `ReviewCap` is `review-cap`, `MergeWait` is `merge-wait`, `MergeTimeout` is `merge-timeout`.
- `Notice::new(kind, item, number, url, head)` keeps its arguments as given; its accessors return them.

### `run_with_fixes` with the new builders (`orq-core`)

Without `with_caps`, `with_merge_wait` and `with_notifier`, `run_with_fixes` is as today, except on the replay cap path below, which no journal written at caps 2 and 2 reaches (fact 16). `with_caps(DEFAULT_CAPS)` is the same as no `with_caps`.

The caps. With `with_caps(caps)`, the run uses `caps` wherever it used `CAPS` (fact 3): the tracked item's caps on the fresh path and on a resume (so in the replay), the round line `orq: <ci failed|review requested changes> at <head>: <d> (round <r> of <cap>)`, the line `orq: fix started: <role> (<reason> round <r> of <cap>) at <head>`, `FixPrompt::new(…, r, cap)` and `Pack::with_fix(…, r, cap)`. The cap refusals are item 015's three lines, with `<cap>` the run's cap:
- `orq refused: item <id> reached its CI round cap on PR #<n> (<cap> failures in a row)`, or `(1 failure in a row)` when `<cap>` is 1;
- `orq refused: item <id> reached its review round cap on PR #<n> (<cap> reviews with Blocking findings)`, or `(1 review with Blocking findings)` when `<cap>` is 1;
- the Why and Next lines are item 015's, unchanged.

The replay cap. In the PR stage's judgment (`Judge::found`, fact 4), when the fix hook is present and the item is `Waiting` right after the replay, orq prints the line `orq: pr #<n> <url> at <h>` as today and then, with no `statuses` call and no round line:
1. the reason is CI when `rounds().ci_failures >= caps.ci`, else review; `<k>` is the journal's count for that reason: the peak of its count (`ci_failures` or `review`) while the same fix rows are replayed with no cap, never below `rounds()` (amended by item 062, spec-06 point 8); `<cap>` is that reason's cap;
2. the cap notice (below), with the live head `<h>`;
3. this refusal for CI, `<k> failures` written `1 failure` when `<k>` is 1:
   - `orq refused: item <id> reached its CI round cap on PR #<n> (<k> failures in a row)`
   - `Why: the journal's fix rows already count <k> for CI and this run's CI cap is <cap>, so orq read no status at <h> and starts no fix session; the item waits for a person`
   - `Next: run orq run again with --ci-cap above <k> (orq then reads the statuses at <h> and starts a fix round only if one fails), or check shipcraft/ci and shipcraft/review at <h> yourself, fix any failure on <branch> as AGENTS.md says, then run shipcraft pr on <branch> and merge it yourself with shipcraft merge <n>`
4. or this refusal for review, `<k> reviews` written `1 review` when `<k>` is 1:
   - `orq refused: item <id> reached its review round cap on PR #<n> (<k> reviews with Blocking findings)`
   - `Why: the journal's fix rows already count <k> for review and this run's review cap is <cap>, so orq read no status at <h> and starts no fix session; the item waits for a person`
   - `Next: run orq run again with --review-cap above <k> (orq then reads the statuses at <h> and starts a fix round only if one fails), or check shipcraft/ci and shipcraft/review at <h> yourself, start a review round on <branch> as AGENTS.md says (a new RED, then a GREEN), then run shipcraft pr on <branch> and merge it yourself with shipcraft merge <n>`

This check comes before item 015 choice 13's same-head rule. No row is written.

The notices. With `with_notifier(notifier)`, orq calls `notifier.notify(&notice)` at these points, then prints one progress line: `orq: notified: <event>` when it returned `Ok`, else `orq: notify failed: <why>`. `<why>` is, with control characters but tab dropped: for `Failed`, its detail; for `Missing { program }`, `orq run starts <program> and could not find it`; for `Refused(r)`, the first line of `r`'s text. Nothing else changes after either line.
1. The cap: when a round finds the item `Waiting`, right after the round line and before the cap refusal is returned; and on the replay cap path, right after the `orq: pr #` line: `Notice::new(CiCap or ReviewCap (the reason), <item id>, <PR number>, <PR url, control characters dropped>, <the round's head, or the live head>)`.
2. The merge wait's start: right after the line `orq: waiting for your merge of PR #<n> …`, before the first read: `Notice::new(MergeWait, <item id>, <n>, <url>, <the judged head>)`. This holds on every path that enters the wait, the resume path included.
3. The limit: right before the limit's refusal (below): `Notice::new(MergeTimeout, <item id>, <n>, <url>, <the judged head>)`.
Without `with_notifier`, no notice, no line and no other call.

The merge-wait limit. With `with_merge_wait(minutes)`, the wait (item 009 step 7) changes only here, on every path that enters it:
1. The wait line, as today; then the merge-wait notice, when there is a notifier.
2. `started` = `wall.now()` (`JournalPorts`'s `WallClock`).
3. Each read, as today. After a read that returned the PR open at the judged head (the case that sleeps today), orq reads `wall.now()`. The elapsed time is `now.unix_millis() - started.unix_millis()`, or 0 when `now` is earlier (never a panic). When it is at least `minutes * 60_000`, orq sends the merge-timeout notice (with a notifier) and returns this refusal, with no sleep:
   - `orq refused: PR #<n> was not merged within <m> min`
   - `Why: orq read PR #<n> open at <head> for <m> min or more, with no merge, no close and no new head (the limit --merge-wait gave); orq never merges`
   - `Next: PR #<n> stays open at <url>; merge it yourself with shipcraft merge <n> once you checked it, then run orq run again: it reads the merge and ends the item; to wait longer before the merge, run the same command with a larger --merge-wait or without it, keeping its --ci-cap and --review-cap`
   where `<m>` is `minutes` and `<url>` the PR's url with control characters dropped.
4. Otherwise it sleeps `poll`, as today. A read that ends the wait (merged at the head, merged at another head, closed, a new head, the fifth failed read) ends it as today, with no `now` call. A failed read below five and a read of a PR merged with no merge commit yet sleep as today, with no `now` call.
With `--worktree`, item 017's kept line comes before the refusal, as for any refusal.

Every other line, call, row and refusal of the run is as without the builders. The run lock is released as after any refusal of the PR stage.

### `CommandNotifier` (`orq-adapter-notify`)

`<p>` below is the given `program`'s display text with control characters dropped (not the canonical path).
- `CommandNotifier::new(program)`:
  - a path that is not absolute: `Err(Failed { what: "notify", detail: "<p> is not an absolute path" })`;
  - else `std::fs::metadata(program)` (it follows links): an error, a result that is not a regular file, or a mode with no execute bit (`mode & 0o111 == 0`): `Err(Failed { what: "notify", detail: "<p> is not an executable regular file" })`;
  - else `std::fs::canonicalize(program)`: an error gives the same `Err`; else `Ok`, holding the canonical path, timeout `NOTIFY_TIMEOUT` (10 s), and a shared stop state.
  Nothing is run.
- `with_timeout(timeout)` replaces the timeout.
- `program()` returns the canonical path. Clones share the stop state.
- `notify(notice)`:
  - after `stop`: returns `Failed { what: "notify", detail: "orq is stopping" }` and starts nothing;
  - else runs the canonical path with exactly the five arguments `notice.kind().name()`, `notice.item()` and `notice.url()` with control characters dropped, `notice.number()` in decimal, and `notice.head().as_str()`, in the order event, item, number, url, head; with stdin, stdout and stderr all `Stdio::null()`, `process_group(0)` (so the group id is the program's pid), working directory `/` (never orq's: a program such as `osascript` or `sh` named by `--notify` would read a file named after the event, such as `merge-wait`, from its working directory, which a session of the run can write), and orq's environment minus every variable whose name starts with `GH_`, `GITHUB_` or `SHIPCRAFT_`;
  - a spawn error: `Failed { what: "notify", detail: "cannot start <p>: <the io error>" }`;
  - it waits for the end with `try_wait`, at least every 50 ms. The program's pid is recorded and cleared under the same lock in which `try_wait` reaps it, so `stop` never signals a reaped group. When the timeout passes first, it runs `/bin/kill -s KILL -- -<pid>`; if that cannot start or exits non-zero, it calls `Child::kill`; both happen before the program is reaped. Then it reaps it and returns `Failed { what: "notify", detail: "<p> did not end within <ms> ms; orq killed its process group" }`, where `<ms>` is the timeout in whole milliseconds;
  - exit 0: `Ok(())`; exit code `c` other than 0: `Failed { what: "notify", detail: "<p> exited with code <c>" }`; ended by a signal: `Failed { what: "notify", detail: "<p> ended by a signal" }`; when `stop` was called while it ran: `Failed { what: "notify", detail: "orq is stopping" }`.
  - it writes no file, nothing in `TMPDIR`, and nothing to orq's stdout or stderr.
- `stop()`: marks the shared state stopping and, when a program is running, runs `/bin/kill -s KILL -- -<pid>` on its group. It never blocks longer than that call. The group is never one read from `ps` or the parent's group.

### The command line

- `orq run <project> <item>` takes, in any order after `run` and with `--dry-run`, `--worktree` and `--pack`:
  - `--ci-cap=<n>` and `--review-cap=<n>`: `<n>` is exactly one ASCII digit from `1` to `5`;
  - `--merge-wait=<m>`: `<m>` is one to five ASCII digits, value 0 to 10080 (leading zeros allowed, so `060` is 60);
  - `--notify=<path>`: `<path>`, everything after the first `=`, is not empty and starts with `/`.
- Usage errors, each with today's usage line on stderr, empty stdout and exit 2, before anything else runs: a value that does not have that form (`--ci-cap=0`, `--ci-cap=6`, `--ci-cap=x`, `--ci-cap=+3`, `--ci-cap=12`, `--ci-cap=`, `--merge-wait=10081`, `--merge-wait=-1`, `--merge-wait=123456`, `--notify=`, `--notify=bin/notify`); one of these flags without `=` (`--ci-cap`); one of these flags given twice. The usage line does not change.
- With `--dry-run`, the four flags are checked as above and then ignored: the output is today's dry run, and the notify path is not checked.
- Without `--dry-run`, when `--notify` is given, orq-cli calls `CommandNotifier::new(<path>)` before it installs the signal handlers and before any port call. An `Err` with detail `<d>` is this refusal on stderr, empty stdout, exit 1, and nothing created under the project:
  - `orq refused: --notify names no program orq can run`
  - `Why: <d>`
  - `Next: give --notify the absolute path of an executable file outside the project and its .orq folder, or leave --notify out`
- Then, with `<q>` = the notifier's `program()` and `<P>` = the canonical `<project>` (skipped when it cannot be canonicalized), when `<q>` is inside `<P>` or inside `<P>.orq` (the folder whose name is `<P>`'s with `.orq` appended), with `<f>` that folder, this refusal, empty stdout, exit 1, nothing created under the project:
  - `orq refused: --notify names a program inside <f>`
  - `Why: <q> is inside <f>, which the agent sessions of orq run can write; orq would run what a session wrote, with orq's rights`
  - `Next: give --notify the absolute path of an executable file outside the project and its .orq folder, or leave --notify out`
- Then orq-cli builds today's ports and adds `.with_caps(Caps { ci: <--ci-cap or 2>, review: <--review-cap or 2> })`, `.with_merge_wait(<m>)` when `--merge-wait` is given, and `.with_notifier(&<the CommandNotifier>)` when `--notify` is given, to the `FixPorts` of the checkout `run_with_fixes` runs in (the project, or `W` with `--worktree`). It hands a clone of the notifier to the watcher, which calls its `stop()` right after `agents.stop_session()`.
- spec-04's Behavior gains, written by the GREEN: "`orq run <project> <item> --ci-cap=<n> --review-cap=<n>` sets the round caps (1 to 5, default 2); past a cap, the same `orq run` with a higher `--ci-cap` or `--review-cap` starts the next fix round. `--merge-wait=<minutes>` stops the merge wait after that many minutes with the PR open (default: no limit). `--notify=<program>` runs `<program> <event> <item> <pr number> <pr url> <head>` at a cap (`ci-cap`, `review-cap`), when the merge wait starts (`merge-wait`) and at the merge-wait limit (`merge-timeout`); the program must live outside the project and `<project>.orq`, must treat its arguments as data (quote them, never `eval` them), runs in `/` (use absolute paths), and must ignore arguments after the fifth, which later versions may add (item 020)." The GREEN adds after it this macOS example program, in a fenced block, the form fact 2 ran (text passed as arguments, no quoting of it):

  ```sh
  #!/bin/sh
  exec /usr/bin/osascript -e 'on run argv' -e 'display notification (item 1 of argv & " " & item 2 of argv) with title "orq"' -e 'end run' "$1" "$2"
  ```

### Limits and open points for later items (not tested here)

- The notify program runs in `/`; a script that uses relative paths must change to absolute ones.
- Flags are not stored. A rerun without them uses caps 2 and 2, no limit and no notify program. A person or an orchestrating session repeats them. A plain rerun after a `--ci-cap=1` stop starts a paid fix session (criterion 19 (b)); to keep the stop, rerun with the same flags.
- The caps a run used are not recorded. A later `orq status`, `orq pending` or inbox cannot tell from the journal alone whether an item stopped at its cap. It needs the caps in a row (an additive key) or a row for the cap stop (item 015's Limits). This item leaves both to the item that adds `orq pending`; a durable cap row there must keep the higher flag as a way out.
- The cap refusal's Next line (locked) does not mention the higher cap; spec-04 and the replay cap refusal do.
- The replay cap refusal reads no status, so it fires even when the PR turned green after a hand fix. It fires whenever this run's cap is at or below the journal's count, also on a rerun without the flag after a run with a cap above 2 wrote two fix rows for one reason. Then even a green, approved PR is refused instead of waited on, a regression of item 013's resumed wait for such items. A rerun with a cap above the count goes on. A later item may read the statuses first and refuse only on a failure.
- On a resume with no PR yet, or with a fix not pushed yet, `shipcraft pr` runs before the PR is judged, so the replay cap refusal can come after a push, a CI run and a paid review; then the quoted Shipcraft refusal's lines, if any, come in the order today's stage prints them, and no case pins it.
- No case combines `--pack` with a cap other than 2; the pack's `round <r> of <cap>` is covered only by the live check.
- The timeout's Next line promises that a rerun after the merge ends the item. That was read from item 013's code (fact 14), not run against a real `shipcraft merge`; the live check runs it with a fake `gh` only.
- A higher cap is the only way out of `Waiting` in 0.1, and it costs one more paid round. `orq answer` and a journal row for a person's decision are later items.
- The cap round still writes no row (item 015's Limits), so `orq report` counts no cap stop.
- The merge-wait limit is checked only after a read that finds the PR open at the judged head, so it ends up to one poll (30 s) late. A gh that keeps failing ends the wait after five failed reads, as today, not at the limit. A PR merged with no merge commit yet keeps the wait going past the limit.
- "No activity" ignores comments, reviews, labels and status changes at the same head. A PR a person is discussing is stopped at the limit like a forgotten one.
- The timer starts again on each run. Three runs with `--merge-wait=60` wait three hours in all.
- A wall clock set back during the wait counts as no time passed (the difference is taken as 0); a clock set forward ends the wait early.
- The notify program runs synchronously, up to 10 s, at each notice: a slow program delays the refusal or the wait by that much.
- On a signal, the watcher kills a running notify program's group; the main thread may or may not print `orq: notify failed: orq is stopping` before the watcher exits. No case signals orq while a notify program runs: the adapter's `stop` case and the live check cover it.
- A program's descendants that leave its process group (`setsid`, a daemon) are not killed at the timeout or on a signal.
- orq refuses a notify program only inside the project and `<project>.orq`. The git common dir is inside the project in the usual layout; for a project that is itself a linked worktree it is not checked. `TMPDIR`, `/tmp` and any other folder a session's sandbox or permissions allow are not checked: a session there can still change the program. Keep it in a folder only you write.
- orq does not guard against what the program does while it runs (it holds the run lock); it should only notify.
- The notify program gets orq's environment minus `GH_*`, `GITHUB_*` and `SHIPCRAFT_*`. Other secrets in orq's environment reach it.
- `--notify` is checked once, at the start. A program removed during the run fails at its first notice with `cannot start …`, printed as `orq: notify failed: …`.
- A notice always names a PR in 0.1. A notice with no PR (0.2's inbox, a stuck RED) needs a new constructor and new accessors.
- `with_notifier` keeps one notifier (a second call replaces it). A later inbox that also notifies adds a fan-out adapter, not a second builder.
- A core caller of `with_caps` that passes 0 gets texts such as `(round 1 of 0)`; only the command line bounds the caps.
- No notice for other refusals, for an interrupted run, or for a done item. A person who wants "every stop" wraps `orq run` in a script that checks its exit code.
- The merge-wait notice fires on every resumed wait too, also for a resumed PR already merged with no merge commit yet, which needs no person.
- Item 009's Next line `orq run does not resume` in the wait's other refusals stays, though item 013 made it false (fact 5): locked cases assert it. A later item changes it with its tests.
- The live check, by hand, after the GREEN, recorded in this item's PR:
  - a throwaway clone with no remote, Shipcraft's hooks installed, a mechanical item and a behavior item, with a `shipcraft` wrapper first on `PATH` and fake `gh`, `codex` and `claude` scripts as in item 015's, item 017's and item 018's live checks; a notify script `<S>` outside the clone and its `.orq` folder that appends its arguments, one line per call, to a file in the scratch folder;
  - `orq run <clone> <mechanical item> --worktree --merge-wait=0 --notify=<S>` with the fake `gh` answering the PR open: exit 1, the timeout refusal, `<S>`'s file holds `merge-wait …` then `merge-timeout …`, the worktree kept; then the fake `gh` answers it merged, and the same command exits 0 with `orq: done` and removes the worktree;
  - `orq run <clone> <behavior item> --ci-cap=1 --notify=<S>` with CI failing at the first head: the CI cap refusal with `(1 failure in a row)` and a `ci-cap` line in `<S>`'s file; then `--ci-cap=2`: `ci round 1 of 2` and one fix session;
  - `--pack --ci-cap=3` once with CI failing: the pack names `round 1 of 3`;
  - `--merge-wait=1` with the PR open: the refusal's first line is `orq refused: PR #13 was not merged within 1 min`, at the third read, at least 60 s after the wait line (reads at about 0, 30 and 60 s);
  - `--notify=<clone>/notify.sh`: the inside refusal, exit 1;
  - a notify script that sleeps 60 s, and Ctrl-C while it runs: orq exits 130 and the script's process is gone;
  - once, by hand, `<S>` replaced by a script that runs `osascript` as spec-04's example: the PR records that the notification showed and the script's exit code.

## Frozen interface

```rust
// orq-core: new items only.

/// The caps of every run that sets none: 2 and 2 (item 015).
pub const DEFAULT_CAPS: Caps = Caps { ci: 2, review: 2 };

/// Why orq asks for a person.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum NoticeKind {
    CiCap,
    ReviewCap,
    MergeWait,
    MergeTimeout,
}
impl NoticeKind {
    /// "ci-cap", "review-cap", "merge-wait" or "merge-timeout".
    pub fn name(self) -> &'static str;
}

/// What a notice says: a closed set of facts, never a tool's text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice { /* private */ }
impl Notice {
    pub fn new(kind: NoticeKind, item: &str, number: u64, url: &str, head: Sha) -> Notice;
    pub fn kind(&self) -> NoticeKind;
    pub fn item(&self) -> &str;
    pub fn number(&self) -> u64;
    pub fn url(&self) -> &str;
    pub fn head(&self) -> Sha;
}

/// Port: tells a person. Never gains a required method. Its error never changes a run's result.
pub trait Notifier {
    fn notify(&self, notice: &Notice) -> Result<(), ToolError>;
}

impl<'a> FixPorts<'a> {
    /// The run's round caps (item 020). Without it, `DEFAULT_CAPS`.
    pub fn with_caps(self, caps: Caps) -> FixPorts<'a>;
    /// The merge wait ends with a refusal once the PR stayed open at the judged head this
    /// many minutes, by `WallClock` (item 020). Without it, no limit.
    pub fn with_merge_wait(self, minutes: u32) -> FixPorts<'a>;
    /// Notices at the caps, the merge wait's start and its limit (item 020). Without it, none.
    pub fn with_notifier(self, notifier: &'a dyn Notifier) -> FixPorts<'a>;
}

// orq-adapter-notify (new crate; depends on orq-core only)

/// How long a notify program may run.
pub const NOTIFY_TIMEOUT: Duration = Duration::from_secs(10);

/// Runs a person's program at each notice. Clones share one stop state.
#[derive(Debug, Clone)]
pub struct CommandNotifier { /* private */ }
impl CommandNotifier {
    /// `program`: an absolute path to an executable regular file (links followed once).
    pub fn new(program: &Path) -> Result<CommandNotifier, ToolError>;
    pub fn with_timeout(self, timeout: Duration) -> CommandNotifier;
    /// The canonical path `notify` runs.
    pub fn program(&self) -> &Path;
    /// Kills a running program's process group; every later `notify` starts nothing.
    pub fn stop(&self);
}
impl orq_core::Notifier for CommandNotifier { /* Behavior */ }

// orq-cli: `orq run <project> <item> [--dry-run] [--worktree] [--pack] [--ci-cap=<1-5>]
// [--review-cap=<1-5>] [--merge-wait=<0-10080>] [--notify=<absolute path>]`; the usage line is unchanged.
```

The lines, refusals and arguments are exactly those under Behavior. Every other public item keeps its signature and behavior.

The RED's stubs:
- `DEFAULT_CAPS`, `NoticeKind` and its `name`, and `Notice` with `new` and its accessors are written in full (plain data);
- `FixPorts::with_caps`, `with_merge_wait` and `with_notifier` store their values, and the run ignores them;
- `crates/orq-adapter-notify/Cargo.toml` is `orq-adapter-git`'s with the name changed: `version = "0.0.0"`, `edition.workspace = true`, `rust-version.workspace = true`, `publish.workspace = true`, `[dependencies] orq-core = { path = "../orq-core" }` only, `[lints] workspace = true`. `src/lib.rs` starts with a `//! Adapter:` comment naming the `Notifier` port (ADR-004), as the other adapters do;
- `orq-adapter-notify`'s `lib.rs`: `NOTIFY_TIMEOUT`, `CommandNotifier` holding its path, its timeout and an `Arc<Mutex<…>>` stop state, `with_timeout` and `program` in full; `new` returns `Err(ToolError::Failed { what: "stub".into(), detail: "stub".into() })`, `notify` returns the same error, and `stop` does nothing;
- `architecture/blueprint.toml` lists `orq-adapter-notify` under `[layers.adapters] crates`, and `Cargo.lock` holds its entry;
- `orq-cli` keeps the four flags usage errors until the GREEN.

Test files, all new. No locked file changes:
- `crates/orq-core/tests/notice.rs` (criterion 1);
- `crates/orq-core/tests/run_with_limits.rs` (criteria 2 to 9), copying the fakes and helpers of the locked `replay_same_head.rs` (which holds `run_with_fixes.rs`'s fakes and helpers, and `after_fix`, `replay_base`, `two_rows`, `replay_progress`, `missing_refusal`, `failed_attempt` and what they call);
- `crates/orq-adapter-notify/tests/notify_command.rs` (criteria 10 to 14);
- `crates/orq-cli/tests/run_merge_wait.rs` (criteria 15 to 17), using the locked `fixtures/run_support.rs` and copying `run_pr.rs`'s setup (`prepare`, `pr_script`, `gh_fake`, `command`, `base_lines`, `waiting`, `approved`, `lines`, `read`, `no_writes`, `tmp_empty`);
- `crates/orq-cli/tests/run_merge_wait_worktree.rs` (criterion 18), using `run_support.rs` and copying `run_worktree.rs`'s `mechanical` module and the helpers `run_child`, `w`, `command`, `created`, `kept_line`, `personal` and `untouched`;
- `crates/orq-cli/tests/run_caps.rs` (criterion 19), using `run_support.rs` and copying `run_fix.rs`'s `behavior` module and the helpers `run_child`, `read_rows`, `insert`, `prepare_fix`, `gh_fix`, `read`, `heads`, `prefix_to_round`, `fix_start_json`, `fix_end_json` and `ci_cap`, with the constants they use.

Test safety (items 006 to 019's rules):
- Every folder is under the case's folder in `CARGO_TARGET_TMPDIR` (run_support's `Case`, or a folder per test that the adapter test makes there, canonicalizes and removes). An unwritable place is a regular file where a folder is expected, never `chmod` of a folder. A file without an execute bit is written with `std::fs::write`, whose mode has none; a script gets its mode from `std::fs::set_permissions` on that file only.
- Every notify script is a `/bin/sh` script in the case folder (or, for the refusal cases, in `<P>` or `<P>.orq` of the case) that calls only `/bin/*` and `/usr/bin/*` by absolute path and writes only in the case folder. No test runs `osascript` or shows a notification.
- A process a test starts in the background is one the script recorded by pid in the case folder, and the test checks it is gone with `/bin/kill -s 0 <pid>`; a test never kills a process it did not start. `CommandNotifier` kills only the group whose id is its program's pid.
- A thread a test starts is joined before the test ends.
- Every setup git command goes through `c.git_at` (`GIT_*` removed, `GIT_CEILING_DIRECTORIES`, `HOME` and `XDG_CONFIG_HOME` set). `core.hooksPath` is the case's `hooks` folder.
- orq runs with `PATH` = the case's `bin` and `tools`, `TMPDIR` the case's `tmp`, and the `GH_*` and `GITHUB_*` variables removed, as the copied `command` does; criterion 17 then sets `GH_TOKEN`, `GITHUB_PAT_020` and `SHIPCRAFT_X_020` on that `Command` only. No real `gh`, codex, claude or Shipcraft runs.
- No test sleeps longer than criterion 13's and 14's bounds; the core tests never sleep (the fake `Clock` logs).
- A variable for orq's environment is set on its `Command` only, never with `env::set_var`.

## Acceptance criteria (countable)

### In `orq-core`, pure (`crates/orq-core/tests/notice.rs`)

`H` = forty `b`s, `U` = item 009's url (`https://github.com/victorassisalves/shipcraft-orchestrator/pull/13`).

1. The types (a control: it passes before the GREEN, since the stubs hold these types in full). `DEFAULT_CAPS == Caps { ci: 2, review: 2 }`. `NoticeKind::name` gives `ci-cap`, `review-cap`, `merge-wait` and `merge-timeout` for `CiCap`, `ReviewCap`, `MergeWait` and `MergeTimeout`. `Notice::new(NoticeKind::MergeWait, "002", 13, U, Sha::parse(H).unwrap())` has `kind()` `MergeWait`, `item()` `002`, `number()` 13, `url()` `U` and `head()` `H`, and equals a second notice built the same way and differs from one built with `MergeTimeout`.

### In `orq-core`, the run (`crates/orq-core/tests/run_with_limits.rs`)

The fakes and helpers are those of the locked `replay_same_head.rs`, copied (`Fake`, `JournalFake`, `Probe`, `FixFake`, `behavior`, `mechanical`, `round`, `fixing`, `cap`, `t`, `replay_base`, `two_rows`, `replay_progress`, `missing_refusal`, `failed_attempt`, what they call, and the constants), with these additions:
- `NotifyFake` (`Notifier`): `notify(n)` logs `notify:<n.kind().name()>:<n.head().as_str()>` in `Fake`'s call log, records `n`, and returns the next queued result, `Ok(())` when none is queued.
- `JournalFake::now` keeps logging `journal:now`. While the call log holds no line that starts `orq: waiting for your merge of PR #`, it returns `t(n)` as before. Once it holds one, it returns the test's queued `Timestamp`s in order, and `t(n)` when the queue is empty.
- `limited(j, x, caps, minutes, notifier)` is `fixing` with `FixPorts::new(…)` followed by `.with_caps(caps)` when `caps` is `Some`, `.with_merge_wait(minutes)` when `minutes` is `Some`, and `.with_notifier(notifier)` when `notifier` is `Some`. "The twin" is `fixing` on a second, identical setup with none of the three.
- `capped(reason, cap, head)` is the copied `cap(reason, head)` refusal with `2 failures in a row` replaced by `<cap> failures in a row` (or `1 failure in a row`) and `2 reviews with Blocking findings` by `<cap> reviews with Blocking findings` (or `1 review with Blocking findings`). `replayed(reason, k, cap, head)` is the replay cap refusal of Behavior for item `002`, PR #13, branch `B` and that head, with `k` and `cap` filled in. `T0` = `Timestamp::from_unix_millis(1_800_000_000_000)`; `T0 + d` is `Timestamp::from_unix_millis(1_800_000_000_000 + d in ms)`, and `T0 - d` likewise. `WN` = the line `orq: waiting for your merge of PR #13 (shipcraft merge 13, or the button on <U>); orq never merges`. `TIMEOUT(m)` = `Refusal::new("orq", "PR #13 was not merged within <m> min", "orq read PR #13 open at <H> for <m> min or more, with no merge, no close and no new head (the limit --merge-wait gave); orq never merges", "PR #13 stays open at <U>; merge it yourself with shipcraft merge 13 once you checked it, then run orq run again: it reads the merge and ends the item; to wait longer before the merge, run the same command with a larger --merge-wait or without it, keeping its --ci-cap and --review-cap")`.

2. Defaults are today's (a control that passes before the GREEN). For each of `mechanical()` (the approved path) and `round(false, FixReason::Ci)`: `limited(…, Some(DEFAULT_CAPS), None, None)` gives the twin's result, progress, call log and journal rows exactly.
3. Cap 1, fresh, behavior lane.
   - (a) `round(false, FixReason::Ci)` with `Caps { ci: 1, review: 2 }` and a `NotifyFake`: the result is exactly `capped(FixReason::Ci, 1, H)` (its first line `orq refused: item 002 reached its CI round cap on PR #13 (1 failure in a row)`); the progress is the twin's up to and including its line `orq: pr #13 <U> at <H>`, then exactly `orq: ci failed at <H>: <CI_DESC> (round 1 of 1)` and `orq: notified: ci-cap`. `run` was called twice (the RED and the GREEN), no fix row was appended, there is no `ci_record:` call, the notifier got exactly `[Notice::new(CiCap, "002", 13, U, H)]`, and the call log's last entry is `journal:release`.
   - (b) `round(false, FixReason::Review)` with `Caps { ci: 2, review: 1 }` and no notifier: the result is exactly `capped(FixReason::Review, 1, H)` (its first line ends `(1 review with Blocking findings)`); the last progress line is `orq: review requested changes at <H>: <REVIEW_DESC> (round 1 of 1)`; no `notify:` call and no `orq: notified` line; there is no `review:` call (the comment is not read) and no fix row.
4. A higher cap on a resume (choice 3). `replay_base(ci())` with the rows `two_rows(FixReason::Review, FixReason::Ci)` (the locked `newest_ci_at_same_head_keeps_ci_cap` stops these with the CI cap at `F1`, `round 2 of 2`), with `Caps { ci: 3, review: 2 }`:
   - the result is exactly `missing_refusal(F1)` (the fake's fix session is a missing claude);
   - the progress is `replay_progress()`, then `orq: ci failed at <F1>: <CI_DESC> (round 2 of 3)` and `orq: fix started: claude (ci round 2 of 3) at <F1>`;
   - `run` was called once, and `failed_attempt(&j, 3)` holds; the fix session's prompt is `FixPrompt::new(&f.spec, <the spec's path>, &FixEvidence::ci(<F1>, &ci()[0], &record()), 2, 3).with_brief(GREEN_BRIEF).to_string()`.
5. A lower cap that the replay alone reaches (choice 3).
   - (a) The same setup as criterion 4 with `Caps { ci: 1, review: 2 }` and a `NotifyFake`: the result is exactly `replayed(FixReason::Ci, 1, 1, F1)` (first line `orq refused: item 002 reached its CI round cap on PR #13 (1 failure in a row)`, Why `the journal's fix rows already count 1 for CI and this run's CI cap is 1, so orq read no status at <F1> and starts no fix session; the item waits for a person`); the progress is exactly `replay_progress()` then `orq: notified: ci-cap`; the call log holds no `statuses:` call; `run` was never called; no row was appended; the notifier got exactly `[Notice::new(CiCap, "002", 13, U, F1)]`; the call log's last entry is `journal:release`.
   - (b) `replay_base(good())` with the rows `two_rows(FixReason::Ci, FixReason::Review)` (the newest row at `H` is a review), `Caps { ci: 2, review: 1 }` and no notifier: the result is exactly `replayed(FixReason::Review, 1, 1, F1)` (first line ends `(1 review with Blocking findings)`, Next starts `run orq run again with --review-cap above 1`), although the queued statuses are green; the progress is exactly `replay_progress()`; there is no `statuses:` call, no `notify:` call and no row appended.
6. The merge-wait notice. `mechanical()` with a `NotifyFake` and no other builder:
   - (a) The result equals the twin's. The progress is the twin's with `orq: notified: merge-wait` inserted right after `WN`. The call log is the twin's with `notify:merge-wait:<H>` and that line inserted right after `WN`, so the notice comes before the first `pull_request_number`. The notifier got exactly `[Notice::new(MergeWait, "901", 13, U, H)]`.
   - (b) With the notifier's first result `Err(ToolError::Failed { what: "notify".into(), detail: "d\u{1b}[0m".into() })`: the result equals the twin's (`Ok`, merged), and the line after `WN` is `orq: notify failed: d[0m`.
   - (c) As criterion 3 (a), with the notifier's first result that same error: the result is still exactly `capped(FixReason::Ci, 1, H)`, and the last progress line is `orq: notify failed: d[0m`.
   - (d) The resume path. `replay_base(good())` with the rows `two_rows(FixReason::Review, FixReason::Ci)` (the PR is open at `F1`, CI and review pass, and the wait reads it merged at `M`) and a `NotifyFake`: the result equals the twin's (`Ok`, merged); the progress is the twin's with `orq: notified: merge-wait` inserted right after its `WN` line; the notifier got exactly `[Notice::new(MergeWait, "002", 13, U, F1)]`.
7. The limit is reached. Here the twin is `fixing` on `mechanical()` with its default views (open at `H`, then merged at `M`); only its progress up to `WN` and its rows are compared. `mechanical()` with its views set to two reads of the PR open at `H` (`pr(PrState::Open, H, None)` twice, nothing after), `with_merge_wait(60)`, and the queued times `T0`, `T0 + 3_599_999 ms`, `T0 + 3_600_000 ms`:
   - (a) Without a notifier: the result is exactly `TIMEOUT(60)`. The progress is the twin's up to and including `WN`, and nothing after it. The calls after `WN` are exactly `journal:now`, `pull_request_number`, `journal:now`, `sleep`, `pull_request_number`, `journal:now`, `journal:release` (the elapsed time equal to the limit ends the wait; one ms less does not). The journal rows equal the twin's.
   - (b) With a `NotifyFake`: the same result; the calls after `WN` are exactly `notify:merge-wait:<H>`, `orq: notified: merge-wait`, `journal:now`, `pull_request_number`, `journal:now`, `sleep`, `pull_request_number`, `journal:now`, `notify:merge-timeout:<H>`, `orq: notified: merge-timeout`, `journal:release`; the notifier got exactly `[Notice::new(MergeWait, "901", 13, U, H), Notice::new(MergeTimeout, "901", 13, U, H)]`.
8. The limit's boundaries. `mechanical()` with `with_merge_wait(0)`, no notifier, and no queued time (so `now` gives `t(n)`):
   - (a) Views: one read open at `H`. The result is exactly `TIMEOUT(0)`; there is no `sleep` call and one `pull_request_number` call.
   - (b) Views: `pr(PrState::Merged, H, None)`, then `pr(PrState::Merged, H, Some(M))`. The result equals the twin's with those views (merged at `M`); one `sleep`; the calls after `WN` are exactly `journal:now`, `pull_request_number`, `sleep`, `pull_request_number`, then the twin's (no `now` after a "merged, no merge commit yet" read).
   - (c) Views: `Err(ToolError::Failed { what: "gh".into(), detail: "x".into() })`, then `pr(PrState::Merged, H, Some(M))`. The result equals the twin's with those views; the progress after `WN` starts with `orq: gh failed: x; reading again in 30 s`; one `sleep`; exactly one `journal:now` after `WN` (a failed read checks no deadline).
9. The limit is not reached, and a clock that goes back. `mechanical()` with its views open at `H`, open at `H`, then `pr(PrState::Merged, H, Some(M))`, `with_merge_wait(61)`, and the queued times `T0`, `T0 - 60_000 ms`, `T0 + 3_600_000 ms`: the result, progress and rows equal the twin's with those views; there are two `sleep` calls and three `journal:now` calls after `WN` (the second read counts as 0 elapsed, with no panic).

### In `orq-adapter-notify` (`crates/orq-adapter-notify/tests/notify_command.rs`)

`D` is a new folder of the case, canonicalized. `script(name, body)` writes `D/<name>` with `#!/bin/sh\n<body>` and mode `0o755`. `B40` = forty `b`s. `N` = `Notice::new(NoticeKind::MergeWait, "002", 13, "https://github.com/victorassisalves/shipcraft-orchestrator/pull/13", Sha::parse(B40).unwrap())`. `slow` is `script("slow", …)` whose body writes `$$` to `D/self.pid`, then runs `/bin/sleep 30 &` and writes `$!` to `D/child.pid`, then creates `D/ready`, then runs `exec /bin/sleep 30`. "Gone" means: the test polls `/bin/kill -s 0 <pid>` every 50 ms for up to 2 s until it fails, for each pid in `D/self.pid` and `D/child.pid`.

10. `new`.
    - `CommandNotifier::new(Path::new("bin/notify"))` is `Err(Failed { what: "notify", detail: "bin/notify is not an absolute path" })`.
    - For `D` itself (a folder), `D/none` (missing), and `D/plain` (written with `std::fs::write`, mode with no execute bit): `Err(Failed { what: "notify", detail: "<the path> is not an executable regular file" })`.
    - `script("ok", "/usr/bin/touch <D>/ran; exit 0")`, and `D/link` a symbolic link to `D/ok`: `new` is `Ok` for both; `program()` is `D/ok` for both (the link resolved). `D/ran` does not exist after the two calls (nothing ran).
11. `notify` runs the program with argv only. `script("rec", …)` whose body appends each argument on its own line to `D/args` (`for a in "$@"; do printf '%s\n' "$a" >> <D>/args; done; /bin/pwd -P > <D>/cwd`), writes `NOISE` to its stdout and its stderr, and exits 0.
    - `CommandNotifier::new(D/rec).unwrap().notify(&N)` is `Ok(())`, and `D/args` is exactly `merge-wait\n002\n13\nhttps://github.com/victorassisalves/shipcraft-orchestrator/pull/13\n<B40>\n`, and `D/cwd` is exactly `/\n`.
    - A second call with `Notice::new(NoticeKind::CiCap, …)` (same other fields) appends `ci-cap` as the first line of the second group.
    - A third call with `Notice::new(NoticeKind::MergeTimeout, "a$(/usr/bin/touch <D>/pwned);b", 13, "https://h/p q/'x'\u{1b}[0m;$(/usr/bin/touch <D>/pwned)", Sha::parse(B40).unwrap())` appends exactly the five lines `merge-timeout`, `a$(/usr/bin/touch <D>/pwned);b`, `13`, `https://h/p q/'x'[0m;$(/usr/bin/touch <D>/pwned)` and `<B40>` (no shell ran; the escape character is dropped).
    - `D` holds only `rec`, `args` and `cwd` afterwards (no `pwned`).
    - Stdin is checked in criterion 17, where orq's stdin is a file.
12. `notify`'s failures.
    - `script("three", "exit 3")`: `Err(Failed { what: "notify", detail: "<D>/three exited with code 3" })`.
    - `script("term", "/bin/kill -s TERM $$")`: `Err(Failed { what: "notify", detail: "<D>/term ended by a signal" })`.
    - `script("gone", "exit 0")`, `new` called, then `D/gone` removed: `notify` is `Err(Failed { what: "notify", … })` with a `detail` that starts with `cannot start <D>/gone: `.
13. The timeout. `CommandNotifier::new(D/slow).unwrap().with_timeout(Duration::from_millis(2000)).notify(&N)`:
    - returns within 10 s, `Err(Failed { what: "notify", detail: "<D>/slow did not end within 2000 ms; orq killed its process group" })`;
    - `D/ready` exists; then both pids are gone.
    - (control) In this case's `D`, `script("ok", "exit 0")`; `CommandNotifier::new(D/ok).unwrap()` with no `with_timeout` returns `Ok(())` for `N` (the default timeout is not hit).
14. `stop`. `n` = `CommandNotifier::new(D/slow).unwrap().with_timeout(Duration::from_secs(20))`, `n2` = `n.clone()`. A thread runs `n.notify(&N)`. The test waits for `D/ready` (polling every 50 ms, up to 5 s), then calls `n2.stop()`:
    - the thread's result arrives within 5 s and is `Err(Failed { what: "notify", detail: "orq is stopping" })`; both pids are gone;
    - the test removes `D/ready`; then `n2.notify(&N)` returns the same error within 1 s, and `D/ready` does not exist (nothing started).

### In `orq-cli`, the merge wait and the flags (`crates/orq-cli/tests/run_merge_wait.rs`)

The setup is `run_pr.rs`'s, copied. `S` is a notify script in the case root that appends one line per call, `<arg1> <arg2> <arg3> <arg4> <arg5> stdin:<n> token:<t> pat:<a> sc:<s>`, to `<case root>/notify.log`, where `<n>` is the byte count `/bin/cat | /usr/bin/wc -c` reads (spaces dropped) `<t>` is `${GH_TOKEN:-none}`, `<a>` is `${GITHUB_PAT_020:-none}` and `<s>` is `${SHIPCRAFT_X_020:-none}`, and writes `NOISE` to its stdout and stderr. `USAGE` = `orq: usage: orq run <project> <item> [--dry-run] | orq --version\n`.

15. The flags.
    - Each of these argument lists after `run <P> 002` exits 2 with empty stdout, stderr exactly `USAGE`, and no `<P>/.git/orq`: `--ci-cap=0`, `--ci-cap=6`, `--ci-cap=x`, `--ci-cap=+3`, `--ci-cap=12`, `--ci-cap=`, `--ci-cap`, `--review-cap=0`, `--merge-wait=10081`, `--merge-wait=-1`, `--merge-wait=123456`, `--notify=`, `--notify=bin/notify`, `--ci-cap=2 --ci-cap=3`, `--merge-wait=5 --merge-wait=5`. These pass before the GREEN (controls).
    - `run <P> 002 --dry-run --ci-cap=5 --review-cap=1 --merge-wait=10080 --notify=/nonexistent/a=b` and `run <P> 002 --merge-wait=060 --dry-run` each exit 0 with stdout equal to `run <P> 002 --dry-run`'s, empty stderr, and no `<P>/.git/orq`.
16. A notify program orq refuses. For each, exit 1, empty stdout, no `<P>/.git/orq`, and no fake program ran (no `codex.calls`, `claude.calls`, `shipcraft.calls` or `gh.calls` file):
    - (a) `<case root>/plain` written with `std::fs::write` (no execute bit). `run <P> 002 --notify=<case root>/plain`: stderr exactly `orq refused: --notify names no program orq can run\nWhy: <case root>/plain is not an executable regular file\nNext: give --notify the absolute path of an executable file outside the project and its .orq folder, or leave --notify out\n`.
    - (b) An executable script `<P>/notify.sh` (mode `0o755`, body `exit 0`). `run <P> 002 --notify=<P>/notify.sh`: stderr exactly `orq refused: --notify names a program inside <P>\nWhy: <P>/notify.sh is inside <P>, which the agent sessions of orq run can write; orq would run what a session wrote, with orq's rights\nNext: give --notify the absolute path of an executable file outside the project and its .orq folder, or leave --notify out\n`.
    - (c) The same script at `<P>.orq/notify.sh` (the folder `<case root>/project with spaces.orq`, made by the test), `run <P> 002 --notify=<P>.orq/notify.sh`: stderr exactly `orq refused: --notify names a program inside <P>.orq\nWhy: <P>.orq/notify.sh is inside <P>.orq, which the agent sessions of orq run can write; orq would run what a session wrote, with orq's rights\nNext: give --notify the absolute path of an executable file outside the project and its .orq folder, or leave --notify out\n`.
17. The merge-wait limit, end to end. Mode `wait-signal` (the fake `gh`'s second `pr view` answers the PR open at HEAD), with `--merge-wait=0 --notify=<S>` after `002`, orq's stdin the file `<case root>/stdin.txt` holding `abc\n` (set on the `Command`), and `GH_TOKEN=t0ken-020, GITHUB_PAT_020=p4t-020 and SHIPCRAFT_X_020=s-020` set on the `Command`:
    - exit 1, in under 25 s (orq never slept the 30 s poll);
    - stdout is exactly `approved(c)`'s lines (they end with the wait line), then `orq: notified: merge-wait` and `orq: notified: merge-timeout`, each with a newline. It holds no `NOISE`;
    - stderr is exactly `orq refused: PR #13 was not merged within 0 min\nWhy: orq read PR #13 open at <g> for 0 min or more, with no merge, no close and no new head (the limit --merge-wait gave); orq never merges\nNext: PR #13 stays open at <U>; merge it yourself with shipcraft merge 13 once you checked it, then run orq run again: it reads the merge and ends the item; to wait longer before the merge, run the same command with a larger --merge-wait or without it, keeping its --ci-cap and --review-cap\n`, where `<g>` is HEAD. It holds no `NOISE`;
    - `notify.log` is exactly `merge-wait 002 13 <U> <g> stdin:0 token:none pat:none sc:none\nmerge-timeout 002 13 <U> <g> stdin:0 token:none pat:none sc:none\n` (the program read no byte of orq's stdin and got no `GH_TOKEN`);
    - `gh.views` holds two lines; no merge command ran (the copied `no_writes`); `tmp` is empty.

### In `orq-cli`, the limit in a worktree (`crates/orq-cli/tests/run_merge_wait_worktree.rs`)

18. The setup is `run_worktree.rs`'s `mechanical::prepare(&c, "committed", &w(&c))`, copied, then `let base = personal(&c);`. The test then rewrites `<case root>/bin/gh`: it asserts the script holds `pr-view-13-merged.json` once and replaces it with `pr-view-13-open-made.json`, so the second `pr view` answers the PR open. `command(&c)` (which adds `--worktree`) with `--merge-wait=0`:
    - exit 1, in under 25 s;
    - stdout's first line is `created(&c)` and its last line is `kept_line(&c)`;
    - stderr has three lines, the first `orq refused: PR #13 was not merged within 0 min`;
    - `w(&c)` exists; `gh.views` is `view\nview\n`; `untouched(&c, &base)` holds.

### In `orq-cli`, the caps (`crates/orq-cli/tests/run_caps.rs`)

The setup is `run_fix.rs`'s `prepare_fix(c, mode)`, copied. The copied `gh_fix` is unchanged; in mode `ci` its views 1 to 3 and statuses 1 to 3 cover both runs of criterion 19 (a) and (b). `S` as in criterion 17. `ci_cap_1(h)` is the copied `ci_cap(h)` with `(2 failures in a row)` replaced by `(1 failure in a row)`.

19. Cap 1, then the default, and the review cap.
    - (a) `prepare_fix(c, "ci")`; `orq run <P> 002 --ci-cap=1 --notify=<S>`: exit 1. Stdout is exactly `prefix_to_round(<g>, "ci")` with its last line's `(round 1 of 2)` written `(round 1 of 1)`, then `orq: notified: ci-cap`. Stderr is exactly `ci_cap_1(<g>)`, where `<g>` is HEAD after the GREEN (`heads`'s first). `claude.runs` is `run\n` (the GREEN only); the journal holds the four rows of the RED and the GREEN, and no fix row; `notify.log` is exactly `ci-cap 002 13 <U> <g> stdin:0 token:none pat:none sc:none\n`.
    - (b) Then the same command without the two flags: exit 1. Stdout is exactly these lines, where `<f>` is HEAD after the fix: `orq: item 002: <TITLE>`, `orq: resuming item 002 at pr on <BRANCH>`, `orq: pr #13 <U> at <g>`, `orq: ci failed at <g>: <CI_DESC> (round 1 of 2)`, `orq: fix started: claude (ci round 1 of 2) at <g>`, `orq: fix ended: exit 0`, `orq: fix committed at <f>`, `orq: shipcraft pr started: feat: item 002, <TITLE>`, `orq: shipcraft pr ended: refused`, `orq: pr #13 <U> at <f>`, `orq: shipcraft pr refused:`, each line of `CI_REFUSAL` prefixed with `orq: > `, and `orq: ci failed at <f>: <CI_DESC> (round 2 of 2)`. Stderr is exactly `ci_cap(<f>)`; `claude.runs` is `run\nrun\n`; the journal has six rows, the last two `fix_start_json(…, "ci", <g>)` and `fix_end_json(…, "ok", Some(<f>), false)`; `gh.views` is `view\nview\nview\n`; `notify.log` is unchanged.
    - (c) A new case: `prepare_fix(c, "review")`; `orq run <P> 002 --review-cap=1`: exit 1. Stdout is exactly `prefix_to_round(<g>, "review")` with its last line's `(round 1 of 2)` written `(round 1 of 1)`. Stderr is exactly `orq refused: item 002 reached its review round cap on PR #13 (1 review with Blocking findings)\nWhy: shipcraft/review is failure at <g>: <REVIEW_DESC>; orq starts no fix session past the cap, and the item waits for a person\nNext: read the review on <U> and start a review round on <BRANCH> as AGENTS.md says (a new RED, then a GREEN), then run shipcraft pr on <BRANCH> and merge it yourself with shipcraft merge 13\n`. `claude.runs` is `run\n`; there is no `gh.comments` file and no fix row.

Which case is which rule's boundary (red.md's "two cases per rule"):
- criteria 1 and 2 are controls (passing before the GREEN, locked as controls);
- criterion 3 (b) is (a)'s boundary: the other reason, no notifier, and the singular text of each reason;
- criterion 5 is criterion 4's boundary (a lower cap against a higher one, same rows), and 5 (b) is 5 (a)'s (the other reason, green statuses, no notifier);
- criterion 6 (b) and (c) are (a)'s: a notifier that fails, at the wait and at the cap; (d) is the resume path;
- criterion 7's `3_599_999 ms` read is the limit's boundary (one ms short sleeps, the limit itself stops); criterion 8 is criterion 7's (limit 0, and the two reads that check no deadline); criterion 9 is the limit not reached, with a clock that goes back;
- criterion 10's link and missing file, criterion 12's three failures and criterion 13's control are the adapter's boundaries; criterion 14 is criterion 13's (a stop instead of a timeout);
- criterion 15's two good lists are its bad lists' boundary; criterion 16 is criterion 17's (a program orq refuses); criterion 18 is criterion 17's in a worktree;
- criterion 19 (b) is (a)'s boundary (the default caps after a run with cap 1), and (c) is (a)'s for the other reason.

### Locked cases the change could affect

None changes, and none is expected to fail. These assert today's behavior, and keep passing because the defaults are today's:
- the state machine with any caps, caps 0 included: `crates/orq-core/tests/item_rounds.rs` (`second_consecutive_ci_failure_reaches_waiting`, `second_blocking_review_reaches_waiting`, `zero_ci_cap_waits_on_first_failure`, `zero_review_cap_waits_on_first_blocking_verdict`, and the rest). `Item`, `Caps` and `Rounds` do not change;
- the texts `(round <r> of 2)`, `fix started: … round 1 of 2`, `(2 failures in a row)` and `(2 reviews with Blocking findings)`: `run_with_fixes.rs` (`caps_count_failures_reset_ci_and_preserve_error_refusals`, `ci_round_checks_facts_journals_fix_and_repeats_pr`, `review_round_quotes_refusal_reads_comment_and_uses_green_brief`, `journal_replay_counts_rounds_since_last_green_and_open_attempt_repeats`, `resume_after_fix_uses_successful_commit_preserves_dirty_and_open_lock_rules`), `replay_same_head.rs` (`newest_review_at_same_head_keeps_review_cap`, `newest_ci_at_same_head_keeps_ci_cap`, and the rest), `run_with_packs.rs` and `pack.rs` (`with_fix(…, 1, 2)`), `fix_prompt.rs`, and in orq-cli `run_fix.rs` (`review_fix_round_end_to_end_journals_commit_and_repeats_pr`, `ci_cap_stops_after_one_fix_and_repeated_resume_spends_no_session`) and `run_pr.rs` line 353: they call `run_with_fixes` without `with_caps`, or run `orq` without `--ci-cap` or `--review-cap`;
- the replay cases (`replay_same_head.rs`, `run_with_fixes.rs` criterion 14, `run_fix.rs`'s second run): none reaches `Waiting` from the replay alone at caps 2 and 2 (fact 16), so the replay cap path never runs there;
- the merge wait's calls and sleeps: `crates/orq-core/tests/run_pr.rs` (`wait_rejects_closed_and_changed_heads_and_waits_for_merge_commit`, `failed_wait_reads_retry_four_times_reset_on_success_and_refuse_missing`, which count `sleep` and `pull_request_number`), `run_item.rs`, `run_journaled.rs`, `run_resumable.rs`, `run_with_fixes.rs` and `replay_same_head.rs` (whole call logs, the 30 s `sleep` assert): without `with_merge_wait` the wait makes no `now` call, and without `with_notifier` no `notify:` call;
- the binary's wait and its signal: `crates/orq-cli/tests/run_pr.rs` (`approved_pr_waits_for_owner_merge_and_never_runs_a_merge_command`, `closed_pr_refuses_after_waiting_line_without_a_merge`, `signals_in_merge_wait_and_shipcraft_pr_preserve_pr_guidance`), `run_journal.rs`, `run_mechanical.rs`, `run_resume.rs`, `run_worktree.rs`, `run_worktree_paths.rs`, `run_pack.rs` and `run_pr_tmpdir.rs`: they pass none of the new flags, and the watcher's extra `stop` call does nothing without `--notify`;
- the usage line and the usage errors (fact 9): the line is unchanged; `-h`, `-x`, `-`, `--bogus`, `--worktrees` and `--packs` stay usage errors;
- item 019's `crates/orq-cli/tests/report.rs`, whose line 373 pins `orq run`'s usage line: unchanged, and `report` arguments never reach `run`'s parser;
- `orq-arch`'s `every_crate_follows_the_blueprint`: the RED adds the new crate to the adapters layer (fact 12), and the crate depends on `orq-core` only;
- the journal cases: no row or key changes (choice 10).

## Expected size

23 new test cases are planned (one per criterion, two each for criteria 3, 5, 7 and 15), at most 33, and no changed case. Budget per criterion:
- criteria 1, 2, 4 and 9: 1 case each (4);
- criteria 3, 5, 7 and 8: at most 2 each (8);
- criterion 6: at most 3 (3);
- criteria 10, 12 and 13: at most 2 each (6);
- criteria 11 and 14: 1 each (2);
- criterion 15: at most 3 (3);
- criterion 16: at most 2 (2);
- criteria 17 and 18: 1 each (2);
- criterion 19: at most 3 (3).

That is at most 33, under the item's limit of 36. The RED may split a criterion's sub-cases into more cases within 36. If it cannot cover a criterion within that, it stops before `shipcraft red` and reports. If the item must be split, the notify program (the `orq-adapter-notify` crate, `Notifier`, `--notify`, and criterion 1's notice part, the notifier asserts of criteria 3, 5, 7 (b) and 19, criteria 6, 10 to 14, 16 and 17's `notify.log`) moves to a follow-up item, and this item keeps the caps, the replay cap and the merge-wait limit.
