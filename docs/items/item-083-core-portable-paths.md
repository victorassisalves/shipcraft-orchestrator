# Item 083: the core joins path parts with `/` on every OS, and the Windows job runs the `orq-core` tests (ADR-011 stage 1)

Lane: behavior
Area: *
Branch: item/083-core-portable-paths

A new behavior on Windows, the same output on macOS and Linux. Not a fix of shipped behavior: no release of orq runs on Windows, because the workspace does not compile there (`docs/adr/adr-011.md:13`). Today the core builds 11 paths with `Path::join` or `with_file_name` (Measured, fact 2). On Windows these write `\` between the parts, so a queue log reads `/q/q.toml.orq\logs\p1-901.log` where the tests expect `/q/q.toml.orq/logs/p1-901.log`. Of the `orq-core` tests, 95 failed on Windows, which is why the `windows-core` job runs only `cargo check -p orq-core` (`.github/workflows/ci.yml:79-84`, `docs/adr/adr-011.md:32`). This item adds one pure function, `orq_core::paths::join`, which joins a folder and a part with `/` on every OS. All 11 sites build their paths with it. The RED also replaces every `Path::join` in the core's test fakes and helpers with `/` text, because on Windows those fakes write `\` too (fact 4). Then the `windows-core` job runs `cargo test -p orq-core --locked`, a case in `orq-arch` holds that step in the lock, and ADR-011's stage 1 says that the core's behavior is now the same on Windows. Facts are at main cc7d87c: no file under `crates/orq-core` or `.github` changed between 4c0eec3, where the code was measured, and cc7d87c (`git diff --name-only 4c0eec3 cc7d87c`), and the doc lines were re-taken at cc7d87c.

Status: draft by Claude for the RED. On 2026-12-11 Victor gave the orchestrating session full autonomy over the architecture items (ADR-011, ADR-012). It decides each open point with the recommended default and lists it, so it takes the choices below as the owner's, and the PR lists them:
- choice 1: the lane is behavior, with a RED and a GREEN, and the RED runs `shipcraft red` without `--fix`. On Windows the core's output changes (fact 3), and the new function's cases fail against its stub on macOS (criteria 1 to 4). It is not `--fix`: no released orq ran on Windows, so no release shipped the defect.
- choice 2: the rule is "every path the core builds joins its parts with `/`". A path the core receives keeps its text: one the user gave, or one git or an adapter reports. So a Windows queue file `C:\q\q.toml` gives the log `C:\q\q.toml.orq/logs/p1-901.log`. Windows takes `/` as a separator, and `\` stays in what the user typed. Rewriting every received path to `/` would touch the 43 `display()`, `to_string_lossy()` and `to_str()` sites of `crates/orq-core/src`. It would also change text the user gave, for no test that needs it. That is open decision (b).
- choice 3: the interface takes the separator as an argument (`join_with`), and `join` passes `std::path::MAIN_SEPARATOR`. macOS cannot produce a Windows `Path::join`, so without the argument no case run on macOS could pin the Windows rule. With it, a GREEN that writes `join_with` as `base.join(part)` fails criterion 2 on macOS (`C:\` and `x` give `C:\/x`, not `C:\x`). `std::path::MAIN_SEPARATOR` is a constant of `std::path`, which item 074 allows in the core (`crates/orq-arch/src/lib.rs:105`). The core needs no `cfg`, which ADR-011 keeps in the support layer (`docs/adr/adr-011.md:34`).
- choice 4: a part may hold `/` between its own parts, so `join(common, "orq/journal.jsonl")` is one call where today there are two `join`s. On Unix the bytes are those of `Path::join` (criterion 4). Every part the core passes is relative. They are constants, `item-<id>`, `draft-<id>`, `logs/<project>-<item>.log` and a file name read from git. A project name is 1 to 40 of `a`-`z`, `0`-`9` and `-`, and an item id is 1 to 40 of `a`-`z`, `0`-`9` and `_` (`crates/orq-adapter-item-files/src/queue_file.rs:308`, 503). So no part starts with `/`, and the case where `Path::join` replaces the base with an absolute part never comes up (L3).
- choice 5: the cases compare text (`to_str()`, or the bytes on Unix), never `PathBuf`s. On Windows two `PathBuf`s are equal when their parts are, so `/a\b == /a/b` there. A `PathBuf` comparison would pass on Windows with either separator.
- choice 6: the RED converts every `Path::join` in `crates/orq-core/tests`, 37 sites in 16 files, not only the 15 sites whose cases fail on Windows today (fact 4). The emulation of fact 4 cannot model everything Windows does with `\` (`file_name`, `parent`, and equality by parts). The RED's helpers are locked, and the GREEN may not edit them, so a missed fake would cost a redo. A missed core site, in contrast, is the GREEN's to fix. Each site becomes `PathBuf::from(format!(…))` with `/` (Process). No case body changes, and on macOS every converted helper returns the same text as before (fact 5).
- choice 7: criterion 4 is `#[cfg(unix)]`. It pins that `join` is `Path::join` byte for byte on Unix, a non-UTF-8 folder included. A GREEN that goes through `to_string_lossy` would change Unix behavior, and only a byte-level case sees it. Building non-UTF-8 text needs `std::os::unix::ffi::OsStrExt`, which does not exist on Windows. So its `use` sits inside the `#[cfg(unix)]` test function, as a block-scoped `use`, never at the top of `core_paths.rs`: a top-level import would break the build of the Windows job through a locked file, which macOS cannot see. A locked core test already gates one case the same way (`crates/orq-core/tests/queue_loop.rs:275-277`, a block-scoped `use std::os::unix::ffi::OsStringExt`).
- choice 8: the `windows-core` job gains a step `Test orq-core`, `run: cargo test -p orq-core --locked`, right after `Check orq-core`, and it gates (no `continue-on-error`). The comment at `.github/workflows/ci.yml:81-84` goes. The job's header comment (66-68) stays byte for byte: it already says the job "checks and tests orq-core only", and item 077's choice 12 replaces line 68's text verbatim. These change in the GREEN commit, with ADR-011, `docs/architecture.md`, `README.md` and spec-06 (Behavior, "CI and docs"). Criterion 5 holds the step in the lock (choice 13).
- choice 9: before the RED, the orchestrating session checks the result on Windows. CI runs only on pull requests and on pushes to main (`.github/workflows/ci.yml:4-7`), so it rebuilds the GREEN state from Process and Behavior on a scratch branch, with the `windows-core` test step, and opens a draft PR. It reads that job, closes the PR, and deletes the branch. It goes ahead only when `cargo test -p orq-core --locked` passes there. That is the only way to see the Windows result before the helpers lock. If a case still fails there, the session adds its fix to Process, measured the same way, before the RED. Its cost: the session needs push and PR rights, and it pushes a scratch branch and opens and closes a draft PR on a public repository outside the item's own PR. A `workflow_dispatch` trigger in `ci.yml` would avoid the PR; that belongs to a later mechanical item, not this one. Done on 2026-12-12: draft PR #129 (closed, branch deleted) built the GREEN state on a46906e; `windows-core` ran `cargo test -p orq-core --locked` with 510 passed and 0 failed, criteria 1 to 3 included, and no fix beyond this doc was needed.
- choice 10: `Area: *`. The item edits 7 core modules (`draft`, `numbers`, `pending`, `queue_loop`, `status`, `worktree`, `repairs`), helpers in 16 locked test files, CI and an ADR. Those files hold the areas `run`, `queue`, `status`, `pending`, `report`, `resume` and `worktree` of earlier items. No merged item names a `core` or `ci` area (`docs/items/*.md`). The drafts 077 (`Area: … arch, ci`), 086 (`Area: fixtures, ci, …`) and 091 also edit `ci.yml`, and `*` serializes 083 against all of them. Item 075, which also crossed the core, used `*` (`docs/items/item-075-panic-lints.md:4`).
- choice 11: the draft folder keeps its place. `main.with_file_name(name)` (`crates/orq-core/src/draft.rs:315`) becomes `join(parent, name)`, where `parent` is `main.parent()`, or `main` itself when it has none. That gives the same bytes as today for an absolute main checkout, for `/`, and for a one-part relative path (fact 5). A main path that ends in `..` is L4.
- choice 12: no source scan forbids `Path::join` in the core. A text scan cannot tell `Path::join` from `[String]::join` or `Areas::join`, which the core uses (`crates/orq-core/src/queue.rs:410`, 414). From this item on, the `windows-core` job is the guard: a new `Path::join` whose text a core test compares fails there. Open decision (a).
- choice 13: the Windows gate is held by a case in the lock, criterion 5, in a new file `crates/orq-arch/tests/windows_ci.rs`. It reads `.github/workflows/ci.yml` as text and requires, inside the `windows-core` job, a line whose trimmed text is `run: cargo test -p orq-core --locked`, and no `continue-on-error`. Without it, a GREEN that wrote only `join_with` and skipped the CI step would pass the lock and a PR whose `windows-core` job never runs the tests. `orq-arch` is the crate whose tests already read repository files (`crates/orq-arch/tests/clippy_bans.rs`), and it runs on macOS. The check is text, not YAML, so it needs no new dependency and tolerates the steps items 077 and 091 add to the same job. It does not see the step's Windows result, which the PR's CI shows (L1).
- choice 14: the header has a `Branch:` line, as the drafts 077 and 091 do. The doc loads with it (fact 7).

## Discovery card

- Problem:
  - On Windows the core writes `\` in the paths it builds: the queue logs, the queue lock, the item worktree `<main>.orq/item-<id>`, the draft worktree, the journal path in `orq report` and `orq pending`, the worktree records `orq status` matches, and the wrong-test report path. 95 `orq-core` tests failed there (fact 1). So the Windows job checks only that the core compiles, and ADR-011 stage 1 leaves "behaves the same" to this item (`docs/adr/adr-011.md:32`).
- Success signal, on macOS and on the Windows CI runner:
  - `orq_core::paths::join` gives `/a/b` for `/a` and `b`, `C:\x` for `C:\` and `x` with separator `\`, and `Path::join`'s exact bytes on Unix (criteria 1 to 4);
  - `ci.yml`'s `windows-core` job has the gating step `cargo test -p orq-core --locked` (criterion 5);
  - that job passes on the PR, with criterion 4 skipped there, and the `test` and `test-macos` jobs pass unchanged. This result is read on the PR's CI, not held by the lock.
- Out of this item:
  - received path text is not rewritten (choice 2, open decision (b));
  - the adapters' paths, such as packs, kept reports, the journal file and the queue lock file, are built by `orq-adapter-*` with `Path::join` and keep the OS separator (L2);
  - a scan or a lint against `Path::join` in the core (choice 12, open decision (a)).
- Process:
  - Before the RED, the orchestrating session runs choice 9's Windows check, then commits this file on main as docs, after `cargo test -p orq-adapter-item-files --locked` passes with it in `docs/items/`. The branch is `item/083-core-portable-paths`.
  - The RED starts from main at cc7d87c or later. If any file Process names changed after cc7d87c, it re-reads it. If a site of fact 2 or fact 4 is no longer as described, it stops and reports.
  - The RED adds `pub mod paths;` to `crates/orq-core/src/lib.rs`, before `mod pr;` (2625). It writes `crates/orq-core/src/paths.rs` with the Frozen interface as a stub: `join` calls `join_with(base, part, MAIN_SEPARATOR)`, and `join_with` returns `PathBuf::new()`. The stub's parameters are `_base`, `_part` and `_separator`. The GREEN drops the `_`, because a parameter's name is not part of the interface.
  - The RED writes `crates/orq-core/tests/core_paths.rs` with criteria 1 to 4. Its only Unix-only import, `use std::os::unix::ffi::OsStrExt`, sits inside criterion 4's `#[cfg(unix)]` function (choice 7); the file has no other `std::os` item, so it compiles on Windows. Choice 9's draft PR checks exactly that file.
  - The RED writes `crates/orq-arch/tests/windows_ci.rs` with criterion 5.
  - The RED changes the 37 test sites of fact 4, and nothing else in a locked file. The forms:
    - `Path::new(D).join(format!("logs/{p}-{i}.log"))` becomes `PathBuf::from(format!("{D}/logs/{p}-{i}.log"))`, and `Path::new(D).join("queue.lock")` becomes `PathBuf::from(format!("{D}/queue.lock"))`;
    - a chain `x.join("orq/items").join(i).join("packs").join(format!("{}.txt", v))`, or its one-`join` form, becomes `PathBuf::from(format!("{}/orq/items/{i}/packs/{}.txt", x.display(), v))`. The kept report path is converted the same way;
    - `root.join(".git")` becomes `PathBuf::from(format!("{}/.git", root.display()))`, and the `.git/worktrees/<name>` fallback becomes `format!("{}/.git/worktrees/{}", root.display(), name)` with `name` the `file_name()` as text;
    - in `status_symlink.rs:55`, `link.join(name)` becomes `format!("{}/{}", link.display(), name)` in a `PathBuf`.

    An import that becomes unused goes. If `shipcraft red` refuses edits to locked helpers, the RED stops and reports. The fallback is the one item 074 named: a mechanical commit of the helper edits alone on main, by the orchestrating session, before a new RED. On macOS those edits change no output (fact 5).
  - At RED, criteria 1 to 5 fail and every locked `orq-core` and `orq-arch` case passes on macOS (facts 5 and 7). If a locked case fails, or a criterion passes, the RED stops and reports before `shipcraft red`.
  - The RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, then `shipcraft red`. It commits the tests, the helper edits, the stub, the `lib.rs` line and the lock in one commit, `test: RED for item 083`.
  - The GREEN writes `join_with`, moves the 11 sites of fact 2 to `crate::paths::join` (Behavior), and makes the six edits of Behavior, "CI and docs": `.github/workflows/ci.yml`, `docs/adr/adr-011.md` (lines 5 and 32), `docs/architecture.md`, `README.md:11` and `docs/specs/spec-06-environment-contract.md:29`. The orchestrating session names all six in the GREEN's prompt, and says the GREEN finds each doc place by its text, since items 077 and 084 edit the same docs. The GREEN runs `cargo fmt` and clippy, and makes one commit.
  - The PR's `windows-core` job is the check of the 11 sites, since no case run on macOS can see them. If it fails on a locked case, the cause decides the repair. A core site's text goes to a fix round of the GREEN's code. A test fake's `\` is a wrong test, which goes through `shipcraft red --redo` with the fake's site named.
  - The merge waits for the `windows-core` job to pass on the PR. `.shipcraft.toml` has `[execution] ci = "local"` and no `suite_checks`, and nothing here establishes that `shipcraft merge` reads that GitHub check, so the orchestrating session reads it itself (`gh pr checks <pr>` shows `windows-core` as pass) before `shipcraft merge`, including under the "merge when all green" rule.
  - After the merge, the orchestrating session records ADR-011's stage 1 text change in Hands-off, which is the source of truth for ADRs (ADR-010). The change carries out what the ADR already planned, so it is an in-place edit, as item 076's was, not an amendment file.

## Measured for this item

1. Windows, before this item. The CI run of commit 903af88 (item 076's branch) ran `cargo test -p orq-core` on `windows-latest` without gating (GitHub Actions run 48921828171, job `windows-core`). 95 cases failed in 23 test files: `draft_join` 6, `draft_journaled` 1, `draft_rows` 1, `draft_session_dir` 2, `numbers` 1, `queue_loop` 9, `queue_loop_notify` 3, `queue_stale_base` 7, `queue_stop` 6, `queue_wait_lines` 9, `repair_pack_run` 2, `repair_redo_commit` 1, `repair_report_case` 1, `repair_report_identity` 2, `repair_resume` 2, `run_in_worktree` 13, `run_in_worktree_paths` 3, `run_in_worktree_symlink` 5, `run_repair` 8, `run_with_packs` 4, `status_symlink` 1, `status_view` 3, `worktree_add_after_change` 5. Every message shows a `\` in a path (`/q/q.toml.orq\logs\p1-901.log`, `/work/project.orq\item-002`, `/work\main.orq\draft-002`, `/w/.git\orq\journal.jsonl`, `/work/project/.git\orq/items\002\packs\…`), or a fake that missed a lookup keyed by `/` text (`left: None`). In 33 of them the expected side holds a `\` too, because the test built it with `Path::join`. Since 903af88, `crates/orq-core/tests` gained only `refusal_codes.rs` (item 082) and `run_session_refusal.rs`. Under fact 3's emulation, `refusal_codes.rs`' `report_refusals_carry_their_codes` fails the same way (`no attempt journal at /w/.git\orq\journal.jsonl`).
2. The core's path builders at 4c0eec3 (the same at cc7d87c), the 11 sites that put a separator into a path:
   - `crates/orq-core/src/numbers.rs:671`, the journal path in `orq report`'s refusal;
   - `crates/orq-core/src/pending.rs:471` (a queue log) and 496 (the journal);
   - `crates/orq-core/src/draft.rs:315`, `with_file_name` then `join`: the draft worktree `<main's folder>/<main's name>.orq/draft-<id>`;
   - `crates/orq-core/src/worktree.rs:175`, the item worktree `<main>.orq/item-<id>`;
   - `crates/orq-core/src/status.rs:516` (the `.orq` folder beside the main checkout) and 538 (a worktree record's built path);
   - `crates/orq-core/src/queue_loop.rs:424-428` (a queue log) and 1047 (`queue.lock`);
   - `crates/orq-core/src/pr/journaled/resumable/repairs.rs:298` and 815, the wrong-test report path shown when no kept copy exists.

   The `.orq` suffixes (`worktree.rs:174`, `status.rs:515`, 832, `queue_source.rs:35`) append text and add no separator. No path `push`, `collect::<PathBuf>`, `set_file_name` or `with_extension` builds a path in `crates/orq-core/src`: a `git grep` at 4c0eec3 of `.push(`, `collect::<PathBuf>`, `set_file_name`, `with_file_name` and `with_extension` finds only vector and string pushes and the `OsString` suffixes. The other `.join(` calls join strings or `Areas`.
3. Emulation on macOS, in a scratch copy of 4c0eec3 with its own target folder, deleted afterwards. Each of the 11 sites and each `Path::join` of fact 4 was rewritten to put `\` between the parts, as Windows does. Then 101 `orq-core` cases failed:
   - 93 of fact 1's 95 by name, plus `report_refusals_carry_their_codes`;
   - not the other 2 of the 95, `locked_record_is_refused_before_reuse` and `prunable_item_branch_is_refused_at_either_path`. Likely cause: on Windows the record `/work/project.orq/item-002` equals the built `/work/project.orq\item-002` by parts, so the core takes another branch and prints the built path, which macOS cannot reproduce;
   - 7 more, 5 in `status_view.rs`, 1 in `status_card.rs` and 1 in `status_symlink.rs`, where, likely, Windows's equality by parts finds a match that the emulation misses. They pass on Windows (fact 1).

   With the 11 core sites writing `/` and the test fakes still writing `\`, 58 cases fail in 14 files, all among fact 1's 95. This reconciles with Windows: the 95 are 37 that the core sites alone fix, plus these 58. With the fakes writing `/` as well, none fails.
4. The test-side sites at 4c0eec3 (the same at cc7d87c): 37 `Path::join` sites in 16 locked files.
   - `crates/orq-core/tests/queue_loop.rs:60`, 158, 352; `queue_loop_answers.rs:60`, 163; `queue_loop_notify.rs:50`, 143; `queue_stale_base.rs:60`, 158; `queue_stop.rs:60`, 165, 315; `queue_wait_lines.rs:60`, 158;
   - `run_with_packs.rs:1157-1160`, `draft_rows.rs:1157-1160` and `draft_journaled.rs:1157-1160`, one chain each;
   - `run_repair.rs:1137`, 1181; `fixtures/repair_gaps_support.rs:1142`, 1186;
   - `status_view.rs:102-103`, 122, 205; `status_base.rs:103-104`, 123, 206; `status_card.rs:103-104`, 123, 206; `draft_rows_readers.rs:103-104`, 123, 206; `status_symlink.rs:55`, 72-73, 92, 174.

   A chain counts as one site. One at a time under fact 3's emulation, 15 of them make cases fail: `queue_loop.rs:60` and 352, the `logs/` helpers of `queue_loop_notify.rs`, `queue_stale_base.rs`, `queue_stop.rs` and `queue_wait_lines.rs`, `run_with_packs.rs`' chain, `run_repair.rs:1137`, both sites of `repair_gaps_support.rs`, `status_symlink.rs:55` and 72-73, and the three of `status_view.rs`. No `collect::<PathBuf>`, `set_file_name`, `with_file_name`, `with_extension` or path `push` is in `crates/orq-core/tests` (grep).
5. A prototype in a scratch copy of 4c0eec3, with its own target folder, deleted afterwards:
   - the RED state (the stub, the `lib.rs` line, criteria 1 to 4 and the 37 helper edits) on macOS: criteria 1 to 4 fail, every other `orq-core` case passes, and `cargo clippy -p orq-core --all-targets --locked -- -D warnings` is clean;
   - the GREEN state: all `orq-core` cases pass, and `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings` are clean. `crates/orq-core/tests` holds no `Path::join` (grep). Nothing outside `orq-core` changes;
   - criterion 4's table includes `/` with `.orq` and `""` with a part, the root and the one-part cases of choice 11.
6. Sizes after `cargo fmt`, in the prototype's GREEN state. `crates/orq-core/src/paths.rs` has 31 lines, 11 of them doc comments. The 7 edited modules and `lib.rs` change by 23 lines added and 13 removed. The 16 test files change by 95 added and 71 removed, and `core_paths.rs` is 89 lines.
7. A prototype of criterion 5 in a scratch clone of cc7d87c, with its own target folder, deleted afterwards. `crates/orq-arch/tests/windows_ci.rs` is 40 lines after `cargo fmt`. At cc7d87c the case fails (the job has no test step). With `ci.yml`'s GREEN edit (the `Test orq-core` step added, the comment at 81-84 removed: 2 lines added, 4 removed) it passes, and `cargo clippy -p orq-arch --all-targets --locked -- -D warnings` is clean. The item doc, with its `Branch:` line, loads: `cargo test -p orq-adapter-item-files --locked` passes with it in `docs/items/`.

## Behavior

### `orq_core::paths` (`crates/orq-core/src/paths.rs`)

`join_with(base, part, separator)` is `base`'s OS text, then `/`, then `part`'s OS text, byte for byte. No `/` is added in two cases:
- when `base` is empty, the result is `part`;
- when `base`'s last byte is `/`, or is `separator` and `separator` is ASCII, the result is `base` then `part`. A non-ASCII `separator` never matches.

`part` is a relative path whose own parts are joined with `/`. `join(base, part)` is `join_with(base, part, std::path::MAIN_SEPARATOR)`. Neither function fails, panics or reads anything outside its arguments. The module's doc comment states the rule of choice 2.

### The 11 sites (fact 2)

Each builds its path with `crate::paths::join`, from the same folder and the same parts in the same order:
- `numbers.rs:671` and `pending.rs:496`: `join(<common dir>, "orq/journal.jsonl")`;
- `pending.rs:471` and `queue_loop.rs:424-428`: `join(<queue folder>, format!("logs/{project}-{item}.log"))`;
- `queue_loop.rs:1047`: `join(folder, "queue.lock")`;
- `worktree.rs:175`: `join(<main>.orq, format!("item-{}", id))`;
- `draft.rs:315`: `join(join(beside, name), format!("draft-{}", id))`, with `beside` as in choice 11;
- `status.rs:516`: `join(parent, folder)`;
- `status.rs:538`: `join(orq_dir, file)`;
- `repairs.rs:298` and 815: `join(root, WRONG_TEST_FILE)`.

Every other path text is unchanged. On macOS and Linux every output is the same byte for byte (criterion 4, fact 5).

### CI and docs (in the GREEN commit)

- `.github/workflows/ci.yml`: right after the step `Check orq-core` (79-80), a step `Test orq-core` with `run: cargo test -p orq-core --locked`, and no `continue-on-error`. The comment at 81-84 goes. The header comment (66-68) stays byte for byte (choice 8).
- `docs/adr/adr-011.md`, the Decision bullet that starts "- Stage 1, Windows builds." (line 32 at cc7d87c). The job runs `cargo check -p orq-core` and `cargo test -p orq-core` (items 076 and 083). The core's tests passed on Windows once item 083 made the core join its path parts with `/` on every OS. On the first run, 95 of them had failed there because the core built paths with `Path::join`. Stage 1 guarantees that the core compiles and behaves the same on Windows, as its tests pin it, and it still does not guarantee that orq runs a session there. The rest of the bullet (item 077, the workspace) stays.
- `docs/adr/adr-011.md:5`, the "Implementation at main" line: its first sentence becomes "Item 076 added the `macos-latest` test job and the Windows job that checks `orq-core`; item 083 made that job run the `orq-core` tests." The rest of the line stays.
- `docs/architecture.md`, `## Rules`: one bullet right after the bullet that starts "Product code does not unwrap, expect or panic" (line 38 at cc7d87c): "The core joins path parts with `/` through `orq_core::paths::join`, never `Path::join`, `PathBuf::push` or `with_file_name`, so the path text it builds is the same on every OS; text it receives keeps its separators. No scan checks this rule: the Windows CI job runs the core's tests (item 083, ADR-011), so it catches only the paths a core test compares."
- `README.md:11`: "Stage 1 has started: a Windows CI job checks that `orq-core` compiles." becomes "Stage 1 has started: a Windows CI job checks that `orq-core` compiles and runs its tests." The rest of the line stays.
- `docs/specs/spec-06-environment-contract.md:29` becomes: "A `windows-latest` job (`windows-core`) runs `cargo check -p orq-core` and `cargo test -p orq-core` only (items 076 and 083). The core joins the path parts it builds with `/` on every OS, so its tests pass there."

## Limits and open points for later items (not tested here)

- L1. The Windows result of the 11 sites and of the helper edits is known by emulation (facts 3 and 4) and by choice 9's draft PR, not by a case that the lock runs on macOS. Criterion 5 holds that the `windows-core` job runs the tests and gates; a GREEN that wrote only `join_with` and the CI step would pass the lock, and the PR's `windows-core` job is what fails it (Process: the merge waits for it). Choice 6 converts every test site to keep a redo unlikely.
- L2. Adapters build paths with `Path::join`: the pack files, the kept wrong-test reports, the journal and lock files, and the agent's session folders. On Windows those keep `\` in the text the core prints when it receives them. Before stage 2 nothing runs them on Windows (`docs/adr/adr-011.md:33`). Item 077's support layer, or a stage 2 item, decides.
- L3. `join` never replaces `base`, even for an absolute `part`, unlike `Path::join`. The core passes no absolute part (choice 4). A later caller with an absolute part gets `base/…/part`.
- L4. A main checkout path that ends in `..` or `.` gets a different draft folder from `with_file_name`'s. git reports the main checkout as an absolute path without them.
- L5. On Windows, `/` is not a separator after a `\\?\` prefix, which `std::fs::canonicalize` returns there. An adapter that resolves a folder that way and hands it to the core would get a path Windows reads as one name with `/` in it. No adapter does it on Windows today (L2).
- L6. `C:` (a drive with no root) and `x` give `C:/x`, which Windows reads as `C:\x` and not as relative to that drive's current folder. The core never receives a bare drive.

Open decisions:
- (a) A guard against `Path::join` in the core, by clippy `disallowed-methods` (`std::path::Path::join`, `std::path::PathBuf::push`, `std::path::Path::with_file_name`, the same list as the architecture rule), or by an `orq-arch` scan. Clippy reads only the nearest `clippy.toml`, so a file in `crates/orq-core` would replace the root one there and drop its `std::env::args` ban (item 057), which `crates/orq-arch/tests/clippy_bans.rs` checks in the root file only. So the bans go in the root `clippy.toml`, allowed outside the core per crate, or a core-level file repeats every root ban. Recommended: clippy, in a later mechanical item, after item 077 settles where the workspace's clippy settings live.
- (b) Rewriting received path text to `/` on Windows, for one form in `orq status --json` and the desktop app. Recommended: not before stage 2, which decides the path form the app shows.

## Frozen interface

New in `crates/orq-core/src/paths.rs`, declared in `crates/orq-core/src/lib.rs` as `pub mod paths;`:

```rust
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// `join_with(base, part, std::path::MAIN_SEPARATOR)`.
pub fn join(base: &Path, part: impl AsRef<OsStr>) -> PathBuf;

/// `base`, then `/`, then `part`, byte for byte. No `/` is added when `base` is empty (the
/// result is `part`) or its last byte is `/` or `separator` (an ASCII `separator`; a
/// non-ASCII one never matches). `part` is relative, its own parts joined with `/`.
pub fn join_with(base: &Path, part: impl AsRef<OsStr>, separator: char) -> PathBuf;
```

Called as `orq_core::paths::join` and `orq_core::paths::join_with`. No other public item changes.

The CI contract criterion 5 reads: the file `.github/workflows/ci.yml`; the job whose line is exactly `  windows-core:` (two spaces), up to the next line indented by exactly two spaces or the end of the file; inside it, a line whose trimmed text is `run: cargo test -p orq-core --locked`, and no line containing `continue-on-error`. The step's name is `Test orq-core`, not checked by the case.

## Acceptance criteria (countable)

Criteria 1 to 4 are each one `#[test]` function with the name given, in `crates/orq-core/tests/core_paths.rs`; criterion 5 is one in `crates/orq-arch/tests/windows_ci.rs`. "The text of" a call is its result's `to_str().unwrap()`. "Fails at the base" means with the stub of Process.

1. `join_puts_one_slash_between_the_folder_and_the_part`. The text of `join(Path::new(base), part)` is:
   - for `/q/q.toml.orq` and `logs/p1-901.log`, `/q/q.toml.orq/logs/p1-901.log`;
   - for `/w/.git` and `orq/journal.jsonl`, `/w/.git/orq/journal.jsonl`;
   - for `/work/project.orq` and `item-002`, `/work/project.orq/item-002`;
   - for `/a/` and `b`, `/a/b`;
   - for `""` and `item-002`, `item-002`;
   - for `rel` and `x`, `rel/x`.

   Fails at the base: empty text.
2. `a_windows_shaped_folder_gets_a_slash_not_a_backslash`. The text of `join_with(Path::new(base), part, '\\')` is:
   - for `C:\work\project.orq` and `item-002`, `C:\work\project.orq/item-002`;
   - for `C:\q\q.toml.orq` and `logs/p1-901.log`, `C:\q\q.toml.orq/logs/p1-901.log`;
   - for `C:\` and `x`, `C:\x`;
   - for `C:/work/` and `x`, `C:/work/x`;
   - for `""` and `x`, `x`.

   Fails at the base: empty text. A `Path::join` on macOS also fails it, at `C:\x`.
3. `with_a_slash_separator_a_backslash_is_part_of_a_name`. The text of `join_with(Path::new("/a\\"), "b", '/')` is `/a\/b`, that of `join_with(Path::new("/w/p1"), "item-9", '/')` is `/w/p1/item-9`, and that of `join_with(Path::new("/aé"), "b", 'é')` is `/aé/b` (a non-ASCII separator never matches). For each of (`/a`, `b`), (`/a/`, `b`), (`""`, `b`), (`C:\`, `b`) and (`/a\`, `b/c`), the text of `join` equals the text of `join_with` with `std::path::MAIN_SEPARATOR`. Fails at the base: empty text, at its first row. The first three rows make the case fail; the five equality rows pass against the stub (both sides empty) and are controls inside the case.
4. `on_unix_join_is_path_join_byte_for_byte`, under `#[cfg(unix)]`. `join` of the folder with bytes `/w/p\xff` (through `std::os::unix::ffi::OsStrExt`, imported inside this function, choice 7) and `orq` has the bytes `/w/p\xff/orq`. For each of (`/a`, `b`), (`/a/`, `b`), (`""`, `b`), (`/a\`, `b`), (`/q/q.toml.orq`, `logs/p1-1.log`) and (`/`, `.orq`), `join(base, part).as_os_str()` equals `Path::new(base).join(part).as_os_str()`. Fails at the base: empty bytes.
5. `windows_core_job_runs_the_core_tests`, in `crates/orq-arch/tests/windows_ci.rs`. It finds the repository root as `clippy_bans.rs` does (`CARGO_MANIFEST_DIR` then `../..`), reads `.github/workflows/ci.yml`, and asserts the CI contract of the Frozen interface: the `windows-core` job exists, has a line `run: cargo test -p orq-core --locked`, and has no `continue-on-error`. Fails at the base: at cc7d87c the job has no test step (fact 7).

Not a case: on the PR's CI, the `windows-core` job runs `cargo test -p orq-core --locked` with every `orq-core` case passing, criterion 4 skipped there, and the `test` and `test-macos` jobs pass (the success signal).

### Locked cases changed in place

None changes its body. The RED edits helpers and fakes in 16 locked files, the 37 sites of fact 4 (Process). The 58 cases fact 3 counts depend on those edits on Windows. On macOS the edits return the same text, so every case passes before and after (fact 5).

### Locked cases the change could affect

On macOS and Linux none is expected to fail. Every built path keeps its bytes (criterion 4, fact 5), and no text, refusal, exit code or journal field changes. On Windows the 95 of fact 1 and `report_refusals_carry_their_codes` are expected to pass (fact 3, the PR's `windows-core` job). Also:
- `crates/orq-adapter-item-files/tests/item_card.rs`, `item_areas.rs` and `item_shipped_fix.rs`: this file loads, its `Area:` is valid, its card is complete, and it has no `Fixes release:` line;
- `crates/orq-arch`: criterion 5 is a new file beside `blueprint.rs`, `clippy_bans.rs` and `sources.rs`, which it does not change (item 084's draft adds its own file); `paths.rs` uses `std::ffi` and `std::path` only, which item 074 allows; no crate and no dependency is added; no test is in `src/`; `paths.rs` has no `unwrap`, `expect` or `panic!` (item 075).

Which case covers which rule's boundary (red.md's "two cases per rule"):
- one `/` between the parts: 1 (the paths of the core's sites, a trailing `/`, an empty folder, a relative folder) and 2 (Windows-shaped folders, a trailing `\` with `\` as the separator, a trailing `/`);
- the separator as an argument: 2 and 3 (a `\` is part of a name when `/` is the separator; `join` is `join_with` with the OS's separator);
- Unix unchanged: 4 (bytes, non-UTF-8, the root) and 3.
- the Windows job runs the core tests and gates: 5 (the step is present; no `continue-on-error`). The step's Windows result is the PR's CI (L1).

## Expected size

5 new test cases (criteria 1 to 5), and no locked case body changed: 5, under the caps of 24 and 40. At RED all 5 fail. Each criterion is one case, and none may split.

Product lines (non-test code), measured in fact 6: about 54 added and 13 removed in `crates/orq-core/src`. CI is measured in fact 7: `.github/workflows/ci.yml` 2 added and 4 removed. Docs are estimated: `docs/adr/adr-011.md` 1 bullet and 1 line changed, `docs/architecture.md` 1 line added, `README.md` and spec-06 1 line changed each, about 5 lines added. That makes about 61 product lines added, about 88 at 1.44x, far under the 1,000-line split rule. Tests, for information only: 89 lines in `core_paths.rs`, 40 in `windows_ci.rs`, and 95 added and 71 removed in the 16 locked files' helpers.
