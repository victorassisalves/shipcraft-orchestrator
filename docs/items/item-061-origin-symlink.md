# Item 061: a symlinked ref folder holds the base, and `main` never moves (0.2 Flow)

Area: base

Fixes release: shipcraft-orchestrator-v0.9.0

A fix of shipped behavior, and escape E7 of spec-06. Item 031 made `orq queue` fetch `origin`'s `main` before a fresh start. spec-05 says the fetch "changes only remote-tracking refs" and orq never moves `main`. When `.git/refs/remotes/origin` is a filesystem symlink to `refs/heads`, git writes the fetched `refs/remotes/origin/main` through the link into `refs/heads/main`. The local `main` jumps to `origin`'s tip, an unpushed commit drops off it, the read then says `Current`, and a fresh item starts on the moved `main`. Item 031's guards see only git symbolic refs, not filesystem links. This item adds one guard to the git adapter's base read and base fetch: a symlink on the ref paths the fetch writes through is refused before any fetch, wherever it points. The queue then holds the project's fresh items with item 031's existing "cannot be read" line. The escape record goes into `docs/escapes/` before the RED.

Status: draft by Claude for the RED. Victor accepted every recommended default of the environment contract on 2026-12-09 (spec-06), and delegated the delivery of the 0.2 items autonomously (item 049's Status). So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: spec-06 point 5's rule for the base, option A: refuse any symlink on `refs/remotes`, `refs/remotes/origin` and each part of `refs/remotes/origin/<base>` (each folder and the ref file), in the common git dir, wherever it points. No aliasing check (option B), no after-the-fact check (option C).
- choice 2: the same walk also covers the local side: `refs/heads` and each part of `refs/heads/<base>`. spec-06 point 3 refuses a write through a symlink before it happens, and its "Enforced by" line names this item for the base fetch's breach. Fact 4 measured two local layouts that move `main` through such a write today. So the local walk enforces point 3; point 5's list names only the remote side. The docs commit before the RED adds one bullet to point 5 that says so (Behavior, Docs). This choice has its own criteria (3, and 11 through the binary). It is open decision (a) below.
- choice 3: the error is `ToolError::Failed { what: "git refs", detail: "<name> is a symlink" }`, where `<name>` is the ref path relative to the common git dir (`refs/remotes/origin`). Not `git fetch`: the queue treats a `git fetch` failure as "the last fetched base decides", which would start the item (fact 7). The wait line is item 031's existing one. No new line, no new reason.
- choice 4: the adapter asks git for the common git dir with one more call, `git rev-parse --path-format=absolute --git-common-dir` (the call `VcsDirs::common_dir` already makes). Two locked cases of item 031 change in place to list it (criteria 8 and 9), as item 031's own review round 1 did when it added `symbolic-ref`. A filesystem-only lookup of `.git` and `commondir` changes no locked case, but it copies git's repository discovery into orq (fact 9).
- choice 5: the guard fails closed on the common git dir too. A printed path that is not absolute, or that holds no `refs` folder, is refused with its own text (criterion 7). Without it, a wrong path would make every part "missing", and the guard would pass with nothing checked.
- choice 6: no reftable exception and no `--show-ref-format` call. In a reftable repository `refs/heads` is a plain file and `refs/remotes` does not exist, so the walk ends by itself. A part that is missing, or that sits below a part that is not a folder, ends that side's walk (fact 5). The locked control for the walk's end is a branch file above the base (criterion 6), which needs no git version; reftable stays a measured fact.
- choice 7: the area is `base`, a name no other item uses. Files shared with other escape items are named under Limits.
- choice 8: the `Fixes release:` line names `shipcraft-orchestrator-v0.9.0`. The guards and the fetch come from 1a530ff (#46): `git blame` on `crates/orq-adapter-git/src/lib.rs` 730 to 900 at a39c229 gives 1a530ff for all 171 lines. `git tag --contains 1a530ff --sort=v:refname | head -1` prints `shipcraft-orchestrator-v0.9.0`. No `Reported at:` line: the notes give the recheck date (2026-12-09) and no time of first report.
- choice 9: the new cases go into two new test files, `crates/orq-adapter-git/tests/remote_base_symlinks.rs` and `crates/orq-cli/tests/queue_symlinked_refs.rs`. Their helpers are copied from item 031's `remote_base.rs` and `queue_stale_base.rs` and trimmed to what they use. Only criteria 8 and 9 edit `remote_base.rs`, in place. Item 007 fact 1 measured that a new RED may change a test file of a closed lock in place, and items 032, 036, 044, 045 and 046 changed cases in place and put their new cases in new files. Appending new cases to a closed lock's file has no precedent here, so this item does not do it.
- choice 10: the docs (`docs/escapes/pr46-fc32c57b9eae-F1.md`, one row of `docs/escapes/README.md`, and the spec-06 bullet of choice 2) go into the same docs commit on main that adds this item file, before the RED, as item 055 choice 8 and item 062 choice 7 do. Not into the GREEN commit: the benchmark later reverts the fix, and the record must survive that revert. Item 056's GREEN also left its record out (dfec887 added it after the merge). The GREEN changes only `crates/orq-adapter-git/src/lib.rs`.

Open decisions for Victor, raised in the PR (the orchestrating session took them as above):
- (a) choice 2, the local side. spec-06 point 5 lists only the remote side; this item reads point 3 as covering the local side too. Striking it after the RED needs `shipcraft red --replace --reason '<why>'` before any GREEN commit (criteria 3 and 11 are locked), or a later item once the GREEN commit exists. The spec-06 bullet then goes in a docs commit.

The file is `docs/items/item-061-origin-symlink.md`, so the branch is `item/061-origin-symlink`. Run it with plain `orq run` (or a queue entry without `--draft`): `.shipcraft.toml` sets no `green_start = "beside-red"`. Item 056 is merged (36c5534), and `docs/escapes/README.md` exists on main with rows of earlier escape items; this item's row goes after every row there.

Sources. AGENTS.md (the `--fix` rule; format and lint), `.shipcraft/briefs/red.md` (two cases per rule; controls are fine), spec-05 (the stale-base paragraph: "The fetch changes only remote-tracking refs", "orq never moves `main`"), spec-06 (environment contract): point 5's rule for the base and its criterion 5, which this item enforces, and point 3 (the write set: a write through a symlink is refused before it happens; its "Enforced by" line names item 061). Item 031 (Behavior steps 1b, 1c and 2 of the adapter, its review round 1 and the changed criteria 9 and 10, cases 16 to 19, choice 5: a base read error holds fresh items), item 007 fact 1 (a closed lock's test file changed in place), item 055 choice 8 and item 062 choice 7 (the record in the docs commit before the RED), item 056 (the escape item's shape, `docs/escapes/`, the `Fixes release:` line as item 040 defines it), items 032, 036 and 046 (locked cases changed in place, new cases in new files), item 020 (the per-criterion budget), item 048 (open decisions raised in the PR). `crates/orq-adapter-item-files/tests/item_areas.rs` and `crates/orq-core/src/card.rs` (the header and card rules this file must pass). The escape record `pr46-fc32c57b9eae-F1`, the escapes README and the contract draft's point 5, all in the notes repository. Code read at a39c229; main moved to 233b6c4 after the first measurements, and `git diff a39c229 233b6c4 -- crates/orq-adapter-git` is empty: `crates/orq-adapter-git/src/lib.rs` (`run_full` 62, `rev_parse_dir` 472, `VcsDirs::common_dir` 501, `has_origin` 717, `remote_base_not_symbolic` 730 to 750, `no_symbolic_local_branch` 752 to 782, `ref_exists` 785, `base_state` 817 to 861, `fetch_base` 863 to 900), `crates/orq-core/src/stale_base.rs` (`BaseRead`, `RemoteBase`), `crates/orq-core/src/queue_loop.rs` at a39c229 (`unread_line` 647, `base_lines` 654, `base_gate` 676, the `git fetch` arm 742), `crates/orq-core/src/status.rs` (`tool` 357; a base error holds fresh items, 325 at a39c229), `crates/orq-cli/src/main.rs` (`GitBaseFetch`, 1302 at a39c229), and the tests `crates/orq-adapter-git/tests/remote_base.rs` and `crates/orq-cli/tests/queue_stale_base.rs`.

## Discovery card

- Problem:
  - With `.git/refs/remotes/origin` a symlink to `refs/heads`, `orq queue`'s base fetch writes `origin`'s `main` into the local `main`. An unpushed commit drops off `main`, and a fresh item starts on the moved `main` with no stale-base wait.
  - orq's rule "orq never moves `main`" (spec-05) breaks, and nothing tells the person. The read-only `orq status` also says the item can start (fresh) for this layout, whatever the local `main` holds, since both refs name one file.
  - The same happens when `refs/heads` is a symlink into `refs/remotes/origin`, or `refs/heads/main` is a symlink to `../remotes/origin/main` (choice 2).
  - The defect passed RED, GREEN and two review rounds of PR #46 (which fixed the git symbolic-ref variant) and was found later by a probe. Nothing records it in the repository.
- Success signal, with real local git, a local bare `origin` ahead of the project, and fake `shipcraft`, `gh`, `codex` and `claude`:
  - `orq queue <file> --once` with that symlink prints exactly `orq queue: project p1 waits for its base: git refs failed: refs/remotes/origin is a symlink; nothing fresh starts in p1 until it can be read` and the done line, exit 0. No fetch runs, no item starts, and `refs/heads/main` is unchanged.
  - `orq status <file>` shows `now p1 901: waits: stale base, it cannot be read: git refs failed: refs/remotes/origin is a symlink; areas a`.
  - The same with `refs/remotes`, the ref file `refs/remotes/origin/main`, `refs/heads` or `refs/heads/main` a symlink, each named in the line. A symlink on any other ref folder (for example `refs/remotes/upstream`) changes nothing.
  - A common git dir that git prints as a relative path, or that has no `refs` folder, is refused before any fetch.
  - `docs/escapes/pr46-fc32c57b9eae-F1.md` and its row exist on main before the RED, with the reproduction, the pre-fix sha and no local path.
- Out of this item:
  - the write-set list in spec-04 (spec-06 point 3's follow-up item);
  - a symlinked `.git`, `.git/refs`, `logs/refs` or common git dir (Limits);
  - `<project>.orq` symlinks (item 060, E6);
  - the other escapes and their records;
  - the notes repository's tables (the orchestrating session updates them after the merge).
- Process:
  - Before the RED: the orchestrating session commits this file, the record, the README row and the spec-06 bullet on main, in one docs commit (choice 10; Behavior, Docs). It then runs criterion 13's commands on that commit.
  - This item is delivered by `orq run`. orq reads the `Fixes release:` line and runs `shipcraft red --fix --fixes-release shipcraft-orchestrator-v0.9.0` (item 040). If the RED session locks the RED itself, it runs that exact command.
  - No stub is needed: the tests call only existing public items (Frozen interface). The RED commit holds the two new test files, the edited `remote_base.rs` and the lock, `test: RED for item 061`. The RED uses exactly the two file names and the twelve function names under Acceptance criteria and adds no other test file; if it cannot, it stops and reports. Before `shipcraft red`, the RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`. The RED writes no test that reads `docs/`.
  - The GREEN adds the guard to `crates/orq-adapter-git/src/lib.rs` (Behavior), runs `cargo fmt` and clippy, and makes one commit. It changes no other file.

## Measured for this item

Checked on 2026-12-09 on macOS (Darwin 27.2.0) with git 2.54.0 (Apple Git-157) and the pinned toolchain 1.99.1, in throwaway folders under the session's scratch folder, deleted afterwards. orq was built from `git archive` copies of a39c229 (the pre-fix build) and of main 7e3ea91 into separate target folders. The fixed build was a copy with the guard under Behavior, after `cargo fmt`. Fake `shipcraft`, `gh`, `codex` and `claude` that exit 97 were first on `PATH`. Nothing ran in the real checkout. No real agent, no real `shipcraft` and no real `gh` ran.

1. At a39c229 and on main 7e3ea91 the escape reproduces. With `refs/remotes/origin -> ../heads`, one unpushed commit on `main` and `origin` one commit ahead: `orq status` says `now p1 901: can start (fresh)`; `orq queue --once` prints `started p1 901 (fresh)`, then the child's end line and the done line, exit 0; afterwards `main` is `up baseline` instead of `local-only-work baseline`. The record's reproduction script (Behavior, Docs), run with a relative binary path, printed exactly the block under "Observed at the pre-fix sha" against the a39c229 build. This was rechecked with the script's final text (its `PATH` with git's own folder and its `HOME`).
2. `refs/remotes -> ../alias`, with `alias/origin -> ../refs/heads`: the same as fact 1, `main` moved.
3. `refs/remotes/origin/main` a symlink file to `../../heads/main`: `main` did not move. git's ref update writes `main.lock` and renames it over the link, so the link is replaced, and the queue printed the ordinary stale-base line (1 commit behind). The rule refuses it anyway ("wherever it points"); its case fails at the base because the read returns `Current`, not an error.
4. The local side (choice 2): `refs/heads -> remotes/origin` (with `refs/remotes/origin/main` a loose ref at `main`, and no `refs/remotes/origin/HEAD`), on the main 7e3ea91 build, and `refs/heads/main` a symlink file to `../remotes/origin/main`, on the a39c229 build: each moved `main` to `up` and started 901 fresh. The adapter is the same in both builds (Sources). For the symlinked `refs/heads/main`, `git for-each-ref --format='%(refname) %(symref)' refs/heads` prints `refs/heads/main ` (no symref) and `git symbolic-ref --quiet refs/heads/main` exits 1, so item 031's guards pass. With a `refs/remotes/origin/HEAD` present, `refs/heads -> remotes/origin` is already caught by item 031's `for-each-ref` guard (`refs/heads/HEAD is a symbolic ref …`).
5. A reftable repository (`git init --ref-format=reftable`): `.git/refs` is a folder, `.git/refs/heads` is a regular file ("this repository uses the reftable format") and `.git/refs/remotes` does not exist. A guard that ended its walk only on `NotFound` refused it with `git refs failed: cannot read refs/heads/main: Not a directory (os error 20)`. Ending the walk on `NotADirectory` too, the fixed build read `NotFetched`, fetched, read `Behind(3)`, and left the local `main` where it was, as the pre-fix build does. A reftable repository with `refs/remotes/origin -> ../heads` is refused (the link is harmless there, since reftable ignores ref files, but the rule fails closed).
6. With the guard under Behavior, the five layouts of facts 1 to 4 each give, on the fixed build, `orq queue: project p1 waits for its base: git refs failed: <name> is a symlink; nothing fresh starts in p1 until it can be read` and the done line, exit 0, with `<name>` `refs/remotes/origin`, `refs/remotes`, `refs/remotes/origin/main`, `refs/heads` and `refs/heads/main`. `orq status` shows `stale base cannot be read: git refs failed: <name> is a symlink` on the project line and `waits: stale base, it cannot be read: …` on the entry. `main` never moved, and the queue ran no fetch: the gathered base read already fails, so the planner holds 901 before the base gate (item 031 choice 5).
7. In `base_gate` (`queue_loop.rs` 742 at a39c229), an `Err(Failed { what: "git fetch", .. })` takes the fallback: when the last fetched base is not `NotFetched`, the queue prints "cannot fetch origin main; the last fetched origin/main decides" and still starts the item. Any other `what` gives `unread_line`. So `what` must not be `git fetch`.
8. The full workspace suite on the fixed build (`cargo test --workspace --locked --no-fail-fast`): 943 passed and exactly 2 failed, `base_state_reads_no_origin_unfetched_current_ahead_and_diverged_without_writes` and `fetch_updates_only_remote_main_even_with_local_branch_refmap_and_tag_config` in `remote_base.rs`, which pin the exact git call list. With the edits of criteria 8 and 9, both pass on the fixed build and fail on main's adapter. In a second full run, `claude_timeout_waits_for_group_and_leaves_no_folder` (`orq-adapter-agent`) also failed once on a 1 s timing bound under load; it passed alone. `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings` were clean with the guard.
9. A filesystem-only lookup of the common git dir (`<project>/.git` as a folder, else its `gitdir: ` line, then that folder's `commondir` file) also passed every locked case, with no case changed, at about 25 more product lines and three more error texts of its own. Choice 4 keeps git's answer instead.
10. Scratch versions of the criteria, written as the criteria below say, failed on the pre-fix adapter exactly as marked ("fails at the base"; the controls 6 and 12 passed) and passed on the fixed build. This covers every sub-case, including 3(a), 5(a) and 5(b) with dangling links, 6's branch file above the base, and both parts of 7. In 3(a) the fixture has no `G/refs/remotes/origin` folder (its `refs/remotes/origin/main` is only in `packed-refs`), so the remote walk ends early and the local walk still runs. A guard whose walk stops at the first missing part of one flat list passes every other case and fails 3(a). A guard that treats `NotADirectory` as an error fails 6 (`cannot read refs/heads/team/main: Not a directory (os error 20)`). A linked worktree of the project (`git worktree add`) has a `.git` file, so a guard that looked under `<project>/.git` would see nothing; `rev-parse --git-common-dir` from the worktree prints the main checkout's `.git` (criterion 4). The CLI file measured 323 lines after `cargo fmt`, clippy clean with `-D warnings`. The adapter file measured 237 lines before this revision split its sub-cases and added criterion 7; about 330 is an estimate.
11. In a clone, `refs/remotes/origin/main` is in `packed-refs` and `.git/refs/remotes/origin` does not exist as a folder after `remote set-head origin -d`; the fixtures create it (`create_dir_all`) where a case needs it. A symlink at a path that already exists needs the old entry removed first. A dangling `refs/heads/team` link leaves `git for-each-ref … refs/heads` at exit 0 with only `refs/heads/main ` printed, and `git symbolic-ref --quiet refs/remotes/origin/team/main` exits 1.
12. The guard as written under Behavior is 41 product lines after `cargo fmt`. `1a530ff` has one parent: PR #46 was squashed. Its final head was 7c763b1a5d15. `base` is a valid area name under item 023's rules, and no other `docs/items/*.md` uses it.

## Choices

1. Option A of point 5: any symlink on the walked paths, wherever it points.
   - spec-06 decides it: "orq refuses a symlink on `refs/remotes`, on `refs/remotes/origin`, or on any part of the base name below it (each folder of `<base>` and the ref file), in the common git dir, wherever it points. It fails closed."
   - Option B (refuse only when the path resolves into `refs/heads`) allows links to another disk, but needs path resolution with `..` parts and links inside `refs/heads`. Option C detects after `main` has moved.
   - So a link to a harmless folder is refused too (criterion 2), and a ref file link that git would replace is refused (fact 3).
2. The local side too (Status choice 2).
   - spec-06 point 3 refuses a write through a symlink before it happens, and its "Enforced by" line names item 061 for the base fetch's breach. The fetch's write of `refs/remotes/origin/<base>` reaches `refs/heads/<base>` through the local links of fact 4. So the walk covers them; it is point 3's rule, not a new one.
   - The fix is the same walk with a second start, `refs/heads`. It costs no new text and no new call.
   - `refs/heads` itself has no `origin` part, so the local walk is `refs/heads`, then each part of `refs/heads/<base>`.
   - A symlink below `refs/heads` on another branch (`refs/heads/other`) is not checked: the fetch writes only `refs/remotes/origin/<base>`, which can reach `refs/heads/<base>` only through these paths or a git symbolic ref (item 031's guards).
3. `what: "git refs"` and a relative name (Status choice 3).
   - `git fetch` would make the queue start the item (fact 7). `git symbolic-ref` and `git for-each-ref` name git commands that did not fail here. `git refs` names the ref store, and `tool()` prints it as `git refs failed: …`, the form of every other base error.
   - The name is relative to the common git dir, as git names refs (`refs/remotes/origin/main is a symbolic ref to refs/heads/main` is item 031's form). It has no local path, so tests match it exactly and the wait line stays short. The person finds it under the common git dir (`git rev-parse --git-common-dir`): the main checkout's `.git`, also for a linked worktree.
   - The detail says only "is a symlink", not its target: "wherever it points" means the target does not matter.
4. One more git call for the common git dir (Status choice 4).
   - `git rev-parse --path-format=absolute --git-common-dir` is git's own answer, for a main checkout, a linked worktree, a `.git` file or a separate git dir. orq already uses it (`VcsDirs::common_dir`, item 012), through the same `rev_parse_dir`.
   - The cost is two locked cases changed in place (criteria 8 and 9): `READS` gains the line, and the `NOENV` counts grow. Item 031's review round 1 changed the same two cases the same way. The alternative (fact 9) avoids that and copies git's discovery into orq.
   - Placement: right after `no_symbolic_local_branch`, in both `base_state` and `fetch_base`. So item 031's cases 16 and 18, which fail at the earlier guards, keep their call lists, and `fetch_base` refuses before the fetch.
5. The common git dir must be usable (Status choice 5).
   - `rev_parse_dir` only strips the newline and refuses an empty result. A git that does not know `--path-format` (before 2.31) could echo the flag and print a relative path; that was not measured. A relative path would be joined to orq's own folder, every part would be missing, and the guard would pass.
   - So the guard refuses a path that is not absolute, or whose `refs` is not a folder (`std::fs::metadata`, which follows links, so a symlinked `.git/refs` still passes, as Limits says). A reftable repository passes: its `refs` is a folder (fact 5).
   - The detail names the path as git printed it. It is a local path, so only this item's own case matches it, built from the fixture's folder.
6. Where the walk ends (Status choice 6).
   - A missing part means nothing below it exists, so there is nothing to write through. A part below a regular file (`NotADirectory`) is the same; it covers reftable (fact 5) and a branch file above the base (criterion 6) with no extra call.
   - Any other error reading a part (for example permission denied on a folder) is `Failed`, `git refs`, `cannot read <name>: <error>`: fail closed. No case covers it (Limits).
   - The walk reads `symlink_metadata` only. It never follows, opens or writes a path.
7. The queue and status lines stay item 031's. The gathered read fails first, so the planner holds the project's fresh items (item 031 choice 5), the queue prints `unread_line`, and no fetch runs (fact 6). The fetch's own guard is the second fence, for any caller that fetches without reading first.
8. The record is one file under one id, `docs/escapes/pr46-fc32c57b9eae-F1.md`, and one row in `docs/escapes/README.md`, both on main before the RED (Status choice 10). The record's pre-fix sha is a39c229a5727f1f4ba4aa7b54c2a1cbb35761d08; the item branches from a later main where the adapter is the same (Sources). The repository is public: the reproduction makes its own folder with `mktemp -d`, writes its own fixtures inline, and prints `<tmp>` for that folder. The pre-fix build comes from `git archive`, so it writes nothing in the reader's checkout. Reverting this item's guard must bring back exactly this escape; the local-side layouts (choice 2) are named in the record's Fix section and are not part of its reproduction.
9. Each sub-case builds its own fixture, and a function builds every sub-case's layout before its first `refused` call (criteria 2, 3 and 5). At RED the first `refused` call fails at the base, so a later setup step would otherwise run first in the GREEN, and a broken one would come back as a wrong test. Built first, a broken setup step fails at RED with its own message.

## Behavior

### The guard (`orq-adapter-git`, `GitCli`, private)

A new step after item 031's adapter step 1c. A private method of `GitCli`, called by `BaseRead::base_state` and `RemoteBase::fetch_base` right after `self.no_symbolic_local_branch()?;` and before anything else either does next. Its name and the way its code is written are free; this item calls it the guard. It takes the base name (`main` in every product call).

1. Runs `self.rev_parse_dir("--git-common-dir")`, so git's argv is exactly `rev-parse --path-format=absolute --git-common-dir`. Its errors are `rev_parse_dir`'s, unchanged (`what: "git rev-parse"`).
2. When the printed path is not absolute, or `<path>/refs` is not a folder (`std::fs::metadata`, which follows links; an error counts as not a folder): returns `Err(ToolError::Failed { what: "git refs", detail: "cannot use the common git dir git printed: <path>" })`, with `<path>` the printed path's `Display`. Nothing is walked.
3. Walks two lists of names, in this order, each name joined to the common git dir:
   - the remote list: `refs/remotes`, `refs/remotes/origin`, then `refs/remotes/origin/<p1>`, `refs/remotes/origin/<p1>/<p2>`, … up to `refs/remotes/origin/<base>`, where `<p1>`, `<p2>`, … are the parts of `<base>` split on `/`;
   - the local list: `refs/heads`, then `refs/heads/<p1>`, … up to `refs/heads/<base>`.
4. For each name in a list, in order, `std::fs::symlink_metadata`:
   - a symlink (dangling or not): returns `Err(ToolError::Failed { what: "git refs", detail: "<name> is a symlink" })` at once;
   - anything else that exists: the next name;
   - an error of kind `NotFound` or `NotADirectory`: the rest of that list is skipped, and the next list starts;
   - any other error: returns `Err(ToolError::Failed { what: "git refs", detail: "cannot read <name>: <the io::Error's Display>" })`.
5. Both lists done with no error: `Ok(())`.

So for `main` the names are, in order: `refs/remotes`, `refs/remotes/origin`, `refs/remotes/origin/main`, `refs/heads`, `refs/heads/main`. The first symlink among them is the one named. The end of the remote list never ends the local list (criterion 3(a)).

### `base_state` and `fetch_base`

- `base_state(base)`: `has_origin`; `NoOrigin` as today; then `remote_base_not_symbolic`, `no_symbolic_local_branch`, the guard, then the reads as today. The call list of a `Current` read is the 7 lines of criterion 8's `READS`.
- `fetch_base(base)`: `has_origin`; `NoOrigin` as today; then `remote_base_not_symbolic`, `no_symbolic_local_branch`, the guard, the fetch, then `base_state` as today (which runs the guard again). When the guard gives `Err`, no fetch runs and no ref is written.
- Nothing else changes: the fetch's argv and environment, item 031's guards and texts, and every other `GitCli` method.

### What the person sees (unchanged code in the core and the CLI)

| Layout in the common git dir | `base_state` and `fetch_base` | `orq queue` line |
|---|---|---|
| `refs/remotes`, `refs/remotes/origin`, a folder of `refs/remotes/origin/<base>`, or that ref file, is a symlink | `Failed`, `git refs`, `<that name> is a symlink` | `orq queue: project <p> waits for its base: git refs failed: <that name> is a symlink; nothing fresh starts in <p> until it can be read` |
| `refs/heads`, a folder of `refs/heads/<base>`, or that ref file, is a symlink (choice 2) | the same, with that name | the same |
| git prints a relative common git dir, or one with no `refs` folder | `Failed`, `git refs`, `cannot use the common git dir git printed: <path>` | the same form, with that detail |
| a symlink elsewhere (`refs/remotes/upstream`, `refs/heads/other`, `refs/tags`) | as today | as today |
| a reftable repository with no such symlink, or a branch file above the base | as today | as today |
| `refs/remotes/origin/<base>` a git symbolic ref, or a local branch a git symbolic ref (unchanged) | item 031's `git symbolic-ref` or `git for-each-ref` error | item 031's line |

`orq status` shows the same error through its existing "stale base cannot be read" texts (fact 6). `orq pending` reads the same base through the same view (item 053) and lists it with its existing `stale_base` entry; that was not measured here. The queue exits 0 when the base is the only reason left, as item 031 says.

There is no override. The person replaces the link with a real folder (for example removes the link, then runs `git fetch origin`), and the next queue cycle reads the base.

### Docs (in the docs commit on main before the RED)

By the orchestrating session, in the commit that adds this file (Status choice 10):

1. `docs/escapes/pr46-fc32c57b9eae-F1.md`: exactly the record below, between the outer four-backtick fences, without the fences.
2. `docs/escapes/README.md`: this row added as the last row of its table, after every row already there. No other line changes.

```text
| [pr46-fc32c57b9eae-F1](pr46-fc32c57b9eae-F1.md): the base fetch moves `main` through a symlinked `refs/remotes/origin` | a39c229a5727 | fc32c57b9eae | 7c763b1a5d15 | data_or_access | shipcraft-orchestrator-v0.9.0 | item 061 |
```

3. `docs/specs/spec-06-environment-contract.md`: under "### 5. Symlinks", "Rule for the base:", this bullet right after the first bullet (the one that ends "It fails closed."). Nothing else in spec-06 changes.

```text
- Under point 3, the same refusal covers `refs/heads` and any part of the base name below it, since the fetch's write of `refs/remotes/origin/<base>` can reach `refs/heads/<base>` through them (item 061).
```

The GREEN changes nothing under `docs/`.

`docs/escapes/pr46-fc32c57b9eae-F1.md`:

````markdown
# pr46-fc32c57b9eae-F1: the base fetch moves `main` through a symlinked `refs/remotes/origin`

- Found by: a probe of PR #46 (`orq queue`'s stale-base gate), at its head fc32c57b9eae. It still reproduced at the PR's final head 7c763b1a5d15.
- Pre-fix sha: a39c229a5727f1f4ba4aa7b54c2a1cbb35761d08 (main, rechecked on 2026-12-09).
- Shipped in: shipcraft-orchestrator-v0.9.0 (PR #46, squashed as 1a530ff).
- Fixed by: item 061 (`docs/items/item-061-origin-symlink.md`).
- Severity: data_or_access. An unpushed commit drops off `main`, and a fresh item starts on the moved `main`.
- Class: environment (a filesystem symlink in the git dir).

## Rule

spec-05, the stale base: "The fetch changes only remote-tracking refs." and "orq never moves `main`." spec-06, point 5: orq refuses a symlink on `refs/remotes`, on `refs/remotes/origin`, or on any part of the base name below it, in the common git dir, wherever it points, and the project's fresh items wait for their base with the "cannot be read" line.

## Reproduction

Build `orq` at the pre-fix sha in a separate folder. From a clone of this repository, run `mkdir <tmp>/pre && git archive a39c229a5727f1f4ba4aa7b54c2a1cbb35761d08 | tar -x -C <tmp>/pre`, then in `<tmp>/pre` run `CARGO_TARGET_DIR=<tmp>/target cargo build --locked -p orq-cli`. This writes nothing in your checkout or its target folder. The toolchain is the one `rust-toolchain.toml` pins (1.99.1). The first build needs crates.io; with the registry already cached, add `--offline`.

Then run this script with the binary's path (`<tmp>/target/debug/orq`), absolute or relative to the folder you run it from. It needs git and a POSIX shell, makes a local bare `origin`, and uses fake `shipcraft`, `gh`, `codex` and `claude` that exit 97.

```sh
#!/bin/sh
# Usage: repro.sh <path to a built orq binary, absolute or relative to the current folder>
ORQ=${1:?usage: repro.sh <orq binary>}
case $ORQ in /*) ;; *) ORQ=$(pwd)/$ORQ ;; esac
[ -x "$ORQ" ] || { echo "repro: $ORQ is not an executable orq binary" >&2; exit 2; }
GITDIR=$(dirname "$(command -v git)") || exit 1
T=$(mktemp -d); T=$(cd "$T" && pwd -P); cd "$T" || exit 1
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 LC_ALL=C; unset ORQ_SESSION
g() { git -c user.name=t -c user.email=t@example.invalid -c commit.gpgsign=false "$@"; }
mkdir -p bin queues p1/docs/items p1/.shipcraft/briefs
# Fake tools: every outside program orq could start exits 97.
for n in shipcraft gh codex claude; do printf '#!/bin/sh\nexit 97\n' > bin/$n; chmod 755 bin/$n; done
printf '[roles]\nred = "codex"\ngreen = "claude"\n' > p1/.shipcraft.toml
printf '# RED\n' > p1/.shipcraft/briefs/red.md; printf '# GREEN\n' > p1/.shipcraft/briefs/green.md
printf '# Item 901: w\n\nArea: a\n' > p1/docs/items/item-901-w.md
g init -q -b main p1; g -C p1 add -A; g -C p1 commit -q -m baseline
g init -q --bare -b main origin.git
g -C p1 push -q "$T/origin.git" main; g -C p1 remote add origin "$T/origin.git"
g -C p1 commit -q --allow-empty -m local-only-work   # an unpushed commit on main
g clone -q origin.git up; g -C up commit -q --allow-empty -m up; g -C up push -q origin main
# Remote-tracking refs kept through a symlinked folder: refs/remotes/origin -> refs/heads.
mkdir -p p1/.git/refs/remotes; ln -s ../heads p1/.git/refs/remotes/origin
printf '[projects.p1]\npath = "%s"\n[queue]\nnow = ["p1 901"]\n' "$T/p1" > queues/q.toml
echo "main before: $(git -C p1 log --format=%s main | paste -sd ' ' -)"
# The fakes first, then git's own folder; HOME keeps your git config away from orq's git.
PATH="$T/bin:$GITDIR:/usr/bin:/bin" HOME="$T" "$ORQ" queue queues/q.toml --once 2>&1 | sed -e "s|$T|<tmp>|g" -e 's/pid [0-9]*/pid <pid>/'
echo "main after:  $(git -C p1 log --format=%s main | paste -sd ' ' -)"
echo "origin main: $(git -C origin.git log --format=%s -1 main)"
cd / && rm -rf "$T"
```

## Observed at the pre-fix sha

```text
main before: local-only-work baseline
orq queue: started p1 901 (fresh), pid <pid>, log <tmp>/queues/q.toml.orq/logs/p1-901.log
orq queue: p1 901 ended with exit 1, pid <pid>, log <tmp>/queues/q.toml.orq/logs/p1-901.log
orq queue: done (--once): every child this orq queue started has ended
main after:  up baseline
origin main: up
```

The local commit `local-only-work` is gone from `main`, and item 901 started fresh on the moved `main`. `orq status queues/q.toml` before the queue run says `now p1 901: can start (fresh)`.

## Expected

`main` stays where it was, no fetch runs, and nothing starts:

```text
main before: local-only-work baseline
orq queue: project p1 waits for its base: git refs failed: refs/remotes/origin is a symlink; nothing fresh starts in p1 until it can be read
orq queue: done (--once): every child this orq queue started has ended
main after:  local-only-work baseline
origin main: up
```

## Root cause

`crates/orq-adapter-git/src/lib.rs` at the pre-fix sha:
- `RemoteBase::fetch_base` (lines 863 to 900) runs `git fetch … origin +refs/heads/main:refs/remotes/origin/main`. With the files ref backend, git writes the loose ref file `refs/remotes/origin/main` in the git dir. When the folder `refs/remotes/origin` is a symlink to `refs/heads`, that file is `refs/heads/main`, so the fetch force-updates the local `main` to `origin`'s tip.
- The guards before the fetch see only git symbolic refs: `remote_base_not_symbolic` (730 to 750, `git symbolic-ref --quiet refs/remotes/origin/main`) exits 1 because the ref file is a plain file, and `no_symbolic_local_branch` (752 to 782) finds no `%(symref)`. Neither looks at the filesystem.
- `BaseRead::base_state` (817 to 861) then compares `refs/heads/main..refs/remotes/origin/main`. Both name the same file, so it reports `Current`, before and after the fetch, and the queue starts the fresh item.

## Fix

`base_state` and `fetch_base` refuse, before any fetch, a symlink on `refs/remotes`, `refs/remotes/origin` or any part of `refs/remotes/origin/<base>`, and on `refs/heads` or any part of `refs/heads/<base>`, in the common git dir (`git rev-parse --path-format=absolute --git-common-dir`), wherever it points. The error is `git refs failed: <name> is a symlink`, and the queue holds the project's fresh items with the "cannot be read" line. The local side covers two more layouts that moved `main` the same way at the pre-fix sha: `refs/heads` a symlink to `remotes/origin`, and `refs/heads/main` a symlink file to `../remotes/origin/main`. A common git dir that git prints as a relative path, or that has no `refs` folder, is refused too, so the check never passes by looking in the wrong folder.

The tests are in `crates/orq-adapter-git/tests/remote_base_symlinks.rs`, `crates/orq-adapter-git/tests/remote_base.rs` (two cases that list git's calls) and `crates/orq-cli/tests/queue_symlinked_refs.rs`.

## Reverting for a benchmark

On a copy of the repository, remove the guard's call from `base_state` and `fetch_base` (or build the pre-fix sha directly). Then these eight tests fail: `symlinked_remote_origin_rejects_reads_and_fetches_without_moving_local_main`, `symlinked_remotes_folder_and_remote_ref_file_are_rejected`, `symlinked_local_heads_and_local_main_are_rejected`, `common_dir_is_checked_from_a_linked_worktree`, `only_parts_of_the_base_name_are_checked` and `an_unusable_common_git_dir_is_refused_before_any_fetch` in `remote_base_symlinks.rs`; `symlinked_remote_origin_holds_fresh_without_fetching_or_moving_main` and `symlinked_local_main_file_holds_fresh_without_fetching_or_moving_main` in `queue_symlinked_refs.rs`. Two cases of `remote_base.rs` that list git's calls also fail, because the guard's `rev-parse` line is gone: `base_state_reads_no_origin_unfetched_current_ahead_and_diverged_without_writes` and `fetch_updates_only_remote_main_even_with_local_branch_refmap_and_tag_config`. These two are controls and still pass: `sibling_links_and_a_branch_file_above_the_base_still_read_and_fetch` and `a_symlink_outside_the_walk_still_fetches_and_holds_a_stale_base`. The reproduction prints the observed text again.
````

## Limits and open points for later items (not tested here)

- Files this item shares with other escape items, which may run beside it under `orq queue` (items 055 to 064):
  - `crates/orq-adapter-git/src/lib.rs`: this item adds one private method after `no_symbolic_local_branch` and one line in each of `base_state` and `fetch_base`.
    - Item 055 (E1, `Area: signal`) adds `with_stop` to `GitCli` and gates `run_full`, which this item's `rev_parse_dir` call goes through. It changes no base method. The guard's call goes through the gate like every other git call.
    - Item 059 (E5, `git switch -c` and `git worktree add -b`) and item 060 (E6, worktree identity) may change other methods of the same file (`create_branch`, `Worktrees`).
    - The areas differ (`base` here), so the queue may run them side by side. No textual overlap is expected. If one of them edits the same functions, the second item to merge rebases before its PR, as a mechanical change, and runs `remote_base.rs` and `remote_base_symlinks.rs`.
  - `docs/escapes/README.md` and spec-06 change only in this item's docs commit on main, before the RED. Docs commits on main are made one at a time, so they do not conflict with each other. A GREEN branch of another escape item that appends its row in its own commit can still meet this row; item 062's Limits names that risk.
- A symlinked `.git`, `.git/refs` or common git dir is not refused: heads and remotes then move together, and the fetch still writes only remote-tracking refs (spec-06 lists only the paths this item walks). `refs/tags` and other remotes' folders are not walked; the fetch writes neither (item 031 fact 3: `--no-tags`, one refspec).
- `logs/refs/remotes/origin`, the reflog the fetch appends to, is not walked. A link there touches `main`'s reflog, not `main`. It belongs to spec-06 point 3's write-set follow-up. Not measured.
- The guard reads the layout once before the fetch. A symlink created between the guard and git's write (a race with another process) is not caught. Detecting afterwards is what spec-06 point 3 rejects as enough, so no after-the-fact check is added.
- The "cannot read <name>" error (Behavior step 4) has no case. A permission error needs a non-root user, and a too-long name gives an OS error text that differs between macOS and Linux and was not measured on Linux. So a GREEN that ends the walk on every error passes every case; the reviewer checks by reading that only `NotFound` and `NotADirectory` end a list.
- No case has two symlinks at once, so the order between the two lists is frozen in Behavior but not tested. Only the local walk's middle parts for a nested base are tested on the dangling-link layout (criterion 5(b)).
- A reftable repository has no case (choice 6): fact 5 measured it with git 2.54.0, and criterion 6 tests the same `NotADirectory` end of the walk on any git.
- A project whose common git dir path is not UTF-8 now gets `git rev-parse failed: the path git printed for --git-common-dir is not UTF-8`, and its fresh items wait. Before this item its base was read. Not tested.
- `orq run` never fetches, and `--worktree` reads no base, so neither is touched. Only `orq queue` (fetch and read), `orq status` and `orq pending` (read) reach the guard.
- The write-set list of spec-06 point 3 in spec-04 stays a follow-up item, not yet numbered.
- The notes repository's escapes table and planned-items table get this item's number and, after the merge, its sha. The orchestrating session does that, outside this repository.
- Live check: none needed. The guard is a local read of git's layout with real git, and the CLI cases run the real binary against real local repositories with fake outside programs.

## Frozen interface

Nothing public is added or changed. The tests call these existing items, whose signatures stay exactly as on main:

```rust
// orq-core (crates/orq-core/src/stale_base.rs and lib.rs), unchanged
pub const BASE_BRANCH: &str = "main";
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum BaseState { NoOrigin, NotFetched, Current, Behind(u32) }
pub trait BaseRead { fn base_state(&self, base: &str) -> Result<BaseState, ToolError>; }
pub trait RemoteBase: BaseRead { fn fetch_base(&self, base: &str) -> Result<BaseState, ToolError>; }
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ToolError {
    Missing { program: String },
    Refused(Refusal),
    Failed { what: String, detail: String },
}

// orq-adapter-git (crates/orq-adapter-git/src/lib.rs), unchanged signatures
impl GitCli {
    pub fn with_program(project: &Path, program: &Path) -> GitCli;
    pub fn with_environment(self, vars: &[(&str, &str)]) -> GitCli;
}
impl orq_core::BaseRead for GitCli { /* + the guard, Behavior */ }
impl orq_core::RemoteBase for GitCli { /* + the guard before the fetch */ }
```

Frozen values the tests check:
- the symlink error: `ToolError::Failed { what: "git refs".into(), detail: format!("{name} is a symlink") }`, `name` one of `refs/remotes`, `refs/remotes/origin`, `refs/remotes/origin/<part>…`, `refs/heads`, `refs/heads/<part>…`, relative, with `/` between parts;
- the common git dir error: `ToolError::Failed { what: "git refs".into(), detail: format!("cannot use the common git dir git printed: {shown}") }`, `shown` the path exactly as git printed it, without its newline;
- the guard's git argv, as the shim logs it: `rev-parse --path-format=absolute --git-common-dir`, with no extra environment (`NOENV`), right after `for-each-ref --format=%(refname) %(symref) refs/heads` and before the next call;
- the binary's lines, from item 031 and unchanged: `orq queue: project <p> waits for its base: git refs failed: <name> is a symlink; nothing fresh starts in <p> until it can be read`, and in `orq status`, `now <p> <id>: waits: stale base, it cannot be read: git refs failed: <name> is a symlink; areas <areas>`.

Not frozen: the guard's name and how its code is written (for example a `const WHAT` or a literal). Only the values above are the contract.

## Acceptance criteria (countable)

Criteria 1 to 12 are each one `#[test]` function, with the name given; criteria 8 and 9 are two locked cases changed in place. Criterion 13 has no test: the RED writes no test that reads `docs/`; the orchestrating session runs its commands. "Fails at the base" marks a case that must fail before the GREEN (measured on the pre-fix adapter, fact 10); "control" marks a case that passes before and after. Every symlink is made with `std::os::unix::fs::symlink(target, link)`, with the relative target given.

### In `orq-adapter-git` (`crates/orq-adapter-git/tests/remote_base_symlinks.rs`)

A new file. Its helpers are copied from `remote_base.rs` and keep only what this file uses (clippy runs with `-D warnings`): the `#[path = "fixtures/run_support.rs"]` support module, `Fixture` (`o` origin, `u` upstream clone, `x`, `p` the project, a clone of `o` with `origin/HEAD` removed; the `bin/git` shim that logs `calls` and `envs`), and its `new`, `sh`, `lines`, `clear_log`, `push2` and `refs`, unchanged. Not `Stamp`, `snap`, `FETCH`, `READS`, `NOENV`, `fetched` or `only_origin_main_changed`. Each `Fixture::new` gets a name of its own, `061-<criterion><sub-case>` (for example `061-3a`). New and changed helpers:
- `Fixture::git_with(&self, dir: &Path, program: &Path) -> GitCli`: the body of `remote_base.rs`'s `git`, with `program` in place of `<root>/bin/git`. `Fixture::git(&self, dir: &Path) -> GitCli` is `self.git_with(dir, &<root>/bin/git)`.
- `fn link(name: &str) -> ToolError`: `ToolError::Failed { what: "git refs".into(), detail: format!("{name} is a symlink") }`.
- `Fixture::ahead_with_local(&self) -> String`: `sh(p, ["commit", "--allow-empty", "-m", "local"])`, `push2()`, then returns `sh(p, ["rev-parse", "refs/heads/main"])` (`m`).
- `Fixture::refused_with(&self, program: &Path, dir: &Path, base: &str, err: ToolError, m: &str)`: `before = refs(dir)`; `git_with(dir, program).base_state(base)` is `Err(err.clone())`; `clear_log()`; `git_with(dir, program).fetch_base(base)` is `Err(err)`; `lines("calls")` is exactly `remote get-url origin`, `symbolic-ref --quiet refs/remotes/origin/<base>`, `for-each-ref --format=%(refname) %(symref) refs/heads`, `rev-parse --path-format=absolute --git-common-dir` (so no fetch ran); `refs(dir)` equals `before`; and `sh(dir, ["rev-parse", "refs/heads/main"])` is `m`.
- `Fixture::refused(&self, dir: &Path, base: &str, name: &str, m: &str)`: `self.refused_with(&<root>/bin/git, dir, base, link(name), m)`.

`G` below is `<p>/.git` of the fixture named. In criteria 2, 3 and 5, every sub-case has its own fixture, and the function builds every sub-case's layout before its first `refused` call (Choices 9).

1. `symlinked_remote_origin_rejects_reads_and_fetches_without_moving_local_main` (the escape). `m = f.ahead_with_local()`. Create `G/refs/remotes` (`create_dir_all`), remove `G/refs/remotes/origin` if it exists (`remove_dir_all`, its error ignored), then symlink `G/refs/remotes/origin` -> `../heads`. `f.refused(&f.p, "main", "refs/remotes/origin", &m)`. Fails at the base (the read is `Current`).
2. `symlinked_remotes_folder_and_remote_ref_file_are_rejected` (boundary of 1: wherever it points, and the ref file). Two fixtures, `a` and `b`; in each, `m = ahead_with_local()`, then `sh(p, ["update-ref", "refs/remotes/origin/main", "refs/heads/main"])` (a loose ref file). (a) Rename `G/refs/remotes` to `G/elsewhere` and symlink `G/refs/remotes` -> `../elsewhere` (a link to a harmless folder). (b) Remove the file `G/refs/remotes/origin/main` and symlink it -> `../../heads/main`. Then `a.refused(&a.p, "main", "refs/remotes", &ma)` and `b.refused(&b.p, "main", "refs/remotes/origin/main", &mb)`. Fails at the base.
3. `symlinked_local_heads_and_local_main_are_rejected` (choice 2). Three fixtures, `a`, `b` and `c`; in each, `m = ahead_with_local()`.
   - (a) The remote walk ends early: assert `!G.join("refs/remotes/origin").exists()` (fact 11). Write `G/parked-main` holding `m` and a newline, remove the file `G/refs/heads/main`, and symlink it -> `../../parked-main`.
   - (b) `sh(p, ["update-ref", "refs/remotes/origin/main", "refs/heads/main"])`; remove the file `G/refs/heads/main` and symlink it -> `../remotes/origin/main`.
   - (c) `sh(p, ["update-ref", "refs/remotes/origin/main", "refs/heads/main"])`; remove the file `G/refs/heads/main`, remove the now empty folder `G/refs/heads` (`remove_dir`), and symlink `G/refs/heads` -> `remotes/origin`.
   - Then `a.refused(&a.p, "main", "refs/heads/main", &ma)`, `b.refused(&b.p, "main", "refs/heads/main", &mb)` and `c.refused(&c.p, "main", "refs/heads", &mc)`. Fails at the base.
4. `common_dir_is_checked_from_a_linked_worktree` (boundary: the common git dir, not `<project>/.git`). `m = f.ahead_with_local()`; `w = <root>/w`; `sh(p, ["worktree", "add", "-b", "work", <w>])`. Create `G/refs/remotes` (`create_dir_all`), remove `G/refs/remotes/origin` if it exists, then symlink it -> `../heads`. `f.refused(&w, "main", "refs/remotes/origin", &m)`. Fails at the base.
5. `only_parts_of_the_base_name_are_checked` (boundary of step 3: each part of a nested base, on both sides, and only those). Two fixtures, `a` and `b`; in each, `m = ahead_with_local()`. Every link here dangles.
   - (a) Create `G/refs/remotes/origin` (`create_dir_all`) and symlink `G/refs/remotes/origin/team` -> `../../../parked`; `G/parked` does not exist.
   - (b) Symlink `G/refs/heads/team` -> `../../parked2`; `G/parked2` does not exist.
   - Then `a.refused(&a.p, "team/main", "refs/remotes/origin/team", &ma)` (its `symbolic-ref` line is `symbolic-ref --quiet refs/remotes/origin/team/main`) and `b.refused(&b.p, "team/main", "refs/heads/team", &mb)`. Then `a.git(&a.p).fetch_base("main")` is `Ok(BaseState::Behind(2))` and `refs/heads/main` of `a` is still `ma`. Fails at the base (the reads are `NotFetched`).
6. `sibling_links_and_a_branch_file_above_the_base_still_read_and_fetch` (control, boundary of 1 to 5 and of step 4's `NotADirectory` end). `m = f.ahead_with_local()`; create `G/parked`; symlink `G/refs/remotes/upstream` -> `../../parked`. `f.git(&f.p).base_state("main")` is `Ok(BaseState::Current)`, then `f.git(&f.p).fetch_base("main")` is `Ok(BaseState::Behind(2))`, and `refs/heads/main` is `m`. Then `sh(p, ["branch", "team"])`; assert `G/refs/heads/team` is a file (`is_file()`); `f.git(&f.p).base_state("team/main")` is `Ok(BaseState::NotFetched)` (the local walk ends at `refs/heads/team/main` with `NotADirectory`).
7. `an_unusable_common_git_dir_is_refused_before_any_fetch` (choice 5, boundary of step 2: fail closed, never walk from a wrong folder). `m = f.ahead_with_local()`. Write the shim `<root>/bin/git-common`, mode 755, each path in it through `quote`:

   ```sh
   #!/bin/sh
   if [ "$*" = "rev-parse --path-format=absolute --git-common-dir" ]; then
     printf '%s\n' "$*" >> <root>/calls
     cat <root>/common
     exit 0
   fi
   exec <root>/bin/git "$@"
   ```

   `bad(shown)` is `ToolError::Failed { what: "git refs".into(), detail: format!("cannot use the common git dir git printed: {shown}") }`. (a) Write `<root>/common` as `.git` and a newline (a relative path): `f.refused_with(&shim, &f.p, "main", bad(".git"), &m)`. (b) Write `<root>/common` as `<root>` (as `to_str`) and a newline (absolute, with no `refs` folder): `f.refused_with(&shim, &f.p, "main", bad(<root as str>), &m)`. Fails at the base (the read is `Current`).

### Locked cases changed in place (`remote_base.rs`, item 031's criteria 9 and 10)

Names, fixtures and every other check stay. Only the expected call lists change:

8. `base_state_reads_no_origin_unfetched_current_ahead_and_diverged_without_writes`. `READS` becomes 7 lines: `rev-parse --path-format=absolute --git-common-dir` is inserted as its fourth line, after `for-each-ref --format=%(refname) %(symref) refs/heads` and before `rev-parse --verify --quiet refs/remotes/origin/main^{commit}` (its type becomes `[&str; 7]`). `assert_eq!(f.lines("envs"), [NOENV; 6])` becomes `[NOENV; 7]`. Fails at the base.
9. `fetch_updates_only_remote_main_even_with_local_branch_refmap_and_tag_config`. `want` becomes `remote get-url origin`, `symbolic-ref --quiet refs/remotes/origin/main`, `for-each-ref --format=%(refname) %(symref) refs/heads`, `rev-parse --path-format=absolute --git-common-dir`, `FETCH`, then `READS` (7 lines): 12 lines. The `envs` list becomes four `NOENV`, then `"0 1 credential.interactive false"`, then seven `NOENV`: 12 entries. Fails at the base.

### In `orq-cli` (`crates/orq-cli/tests/queue_symlinked_refs.rs`)

A new file. Its helpers are copied from `queue_stale_base.rs` and keep only what this file uses: `BIN`, `ONCE`, `FETCH`, `Fixture` with `new`, `fake`, `project`, `queue`, `command`, `run`, `no_children`, `origin`, `fetch_setup`, `ahead`, `stale`, `fetches` and `calls`, its `Drop` check that no live-facing fake ran, and `ok` and `output_lines`. Not `log`, `pid`, `start`, `end`, `gone` or `assert_fresh`. Two new helpers:
- `fn unread(detail: &str) -> String`: `orq queue: project p1 waits for its base: git refs failed: <detail>; nothing fresh starts in p1 until it can be read`.
- `Fixture::held(&self, detail: &str, m: &str)`: `out = run(true)`; `ok(&out)`; `output_lines(&out)` is exactly `[unread(detail), ONCE]`; `fetches()` is empty; `git -C <p1> rev-parse refs/heads/main` is `m`; `no_children()`; `<q.toml.orq>/logs` does not exist. Then `orq status <q.toml>`, run as case 17 runs it (`clean_command`, `ORQ_SESSION` removed, `LC_ALL=C`, `PATH` = `child_path()`), is ok, and its stdout line that starts with `now p1 901:` is exactly `now p1 901: waits: stale base, it cannot be read: git refs failed: <detail>; areas a`.

Each case starts with `project(&[("901", "a")])`, `o = origin()`, and ends with `ahead(&o)`, `queue(&["901"])` before its checks. `G` is `<p1>/.git`.

10. `symlinked_remote_origin_holds_fresh_without_fetching_or_moving_main` (the escape, through the binary). After `origin()`: `commit --allow-empty -m local` on `main` in `P1` (unpushed), `m` = its `refs/heads/main`; `remove_dir_all(G/refs/remotes/origin)` (it exists after `origin()`'s fetch); symlink `G/refs/remotes/origin` -> `../heads`. `held("refs/remotes/origin is a symlink", &m)`. Fails at the base (901 starts fresh and `main` moves).
11. `symlinked_local_main_file_holds_fresh_without_fetching_or_moving_main` (choice 2, through the binary). After `origin()`: `commit --allow-empty -m local` on `main`; `update-ref refs/remotes/origin/main refs/heads/main`; `m` = `refs/heads/main`; remove the file `G/refs/heads/main` and symlink it -> `../remotes/origin/main`. `held("refs/heads/main is a symlink", &m)`. Fails at the base.
12. `a_symlink_outside_the_walk_still_fetches_and_holds_a_stale_base` (control, boundary of 10 and 11). After `origin()`: `m` = `refs/heads/main`; create `G/parked`; symlink `G/refs/remotes/upstream` -> `../../parked`. `out = run(true)`; `ok(&out)`; `output_lines(&out)` is exactly `[stale(), ONCE]`; `fetches()` is exactly `[FETCH]`; `refs/heads/main` is `m`; `no_children()`.

### Docs (no test; the orchestrating session checks it before the RED)

13. On the docs commit on main that adds this file (Status choice 10), each of these holds:
    - `test -f docs/escapes/pr46-fc32c57b9eae-F1.md` succeeds, and the file equals, byte for byte (`diff`), its block under Behavior: the lines inside the four-backtick fence that follows its name, without the fences.
    - `grep -c '^| \[pr46-fc32c57b9eae-F1\](pr46-fc32c57b9eae-F1.md): ' docs/escapes/README.md` prints 1, that line equals the row under Behavior's Docs, item 2, it is the table's last line, and every row the README had before is still there.
    - `grep -c 'Under point 3, the same refusal covers' docs/specs/spec-06-environment-contract.md` prints 1, on the line right after the bullet that ends `It fails closed.`, and that line ends with `(item 061).`
    - `grep -rnE '/Users/|/home/|/private/|/var/folders/|/tmp/|~/' docs/escapes/pr46-fc32c57b9eae-F1.md` prints nothing.

    A mismatch is fixed in that docs commit before the RED starts.

### Locked cases the change could affect

- Changed in place: criteria 8 and 9 (fact 8). No other locked case fails on the fixed build.
- Unchanged and still passing: `remote_base.rs` cases 11, 16 and 18 (`fetch_failures_keep_refs_and_report_first_fatal_line_and_no_origin_skips_fetch`, `symbolic_remote_main_rejects_reads_and_fetches_without_moving_local_main`, `symbolic_local_main_rejects_reads_and_fetches_without_moving_local_branches`): 16 and 18 stop at the earlier guards, so their call lists do not reach the new line; 11 fails at the fetch and pins no call list.
- `queue_stale_base.rs` cases 14, 15, 17 and 19, `status_stale_base.rs` and `pending.rs`: no symlink in their layouts. `queue_stale_base.rs` filters `fetch` calls only. `status_stale_base.rs` counts `remote get-url origin` with `>= 12` and uses a deny-list. `pending.rs` case 12 counts `rev-parse --path-format=absolute --git-common-dir` with `>= 5` and uses a deny-list. The guard only adds calls, so all of them still pass.
- `crates/orq-adapter-item-files/tests/item_areas.rs` (item 023 criterion 10) and the card gate (item 052) load every `docs/items/*.md`, this file among them: its `Area:` line names one valid area, its `Fixes release:` line a well-formed tag, and its card has `Problem`, `Success signal` and countable criteria.
- `orq-arch`'s blueprint case: no crate and no dependency is added.

Which case is which rule's boundary (red.md's "two cases per rule"):
- "a symlink on the remote walk is refused, wherever it points": criteria 1 and 10 are its ordinary cases, 2 and 4 its boundaries;
- "the local walk too" (choice 2): 3 and 11. 3(a) is the boundary of step 3's "the next list starts": the remote walk ends at `NotFound` and the local walk still runs;
- "only the base's parts, on both sides, and the walk ends at a missing or non-folder part": 5 is its boundary, and 6 and 12 are controls;
- "a common git dir that cannot be used is refused" (choice 5): 7, with a relative path and an absolute one;
- "the guard's call is part of every read and fetch": 8 and 9.

## Expected size

10 new test cases (criteria 1 to 7 and 10 to 12) and 2 locked cases changed in place (criteria 8 and 9): 12, the cap. At RED, 10 fail (criteria 1 to 5 and 7 to 11) and 2 pass (controls 6 and 12). Budget per criterion:
- criteria 1 to 7: 1 case each in `remote_base_symlinks.rs` (7); the sub-cases of criteria 2, 3, 5 and 7 stay inside their one function;
- criteria 8 and 9: the 2 locked cases, changed in place (2);
- criteria 10 to 12: 1 case each in `queue_symlinked_refs.rs` (3);
- criterion 13: no case.

That is 12, the cap. If the RED cannot cover a criterion within that, it stops before `shipcraft red` and reports.

Lines, predicted:
- product code: one private method and one call line in each of `base_state` and `fetch_base`, after `cargo fmt` (criteria 1 to 12): 41 lines measured in the scratch fix (fact 12); at 1.44x, 59. The split rule counts product lines, so this item is far under 1,000;
- tests: `remote_base_symlinks.rs` about 330 lines and `queue_symlinked_refs.rs` 323 lines (measured in scratch, helpers included), and 8 changed lines in `remote_base.rs`;
- docs, in the docs commit before the RED: about 95 lines in the record (as written under Behavior), 1 row in `docs/escapes/README.md` and 1 line in spec-06 (criterion 13).

About 800 lines in all.
