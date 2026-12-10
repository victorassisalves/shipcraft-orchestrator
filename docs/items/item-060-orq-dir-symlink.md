# Item 060: a symlinked `<project>.orq` is followed, so orq knows its own worktree (0.2 Flow)

Area: worktree, status

Fixes release: shipcraft-orchestrator-v0.2.0

A fix of shipped behavior: escape E6 of spec-06. orq builds an item's worktree path `W` as `<main checkout>.orq/item-<id>` and never resolves it. When `<main checkout>.orq` is a symlink, git records the worktree at the resolved path, and every check that compares a record with `W` byte for byte fails. Run 1 keeps a worktree and a branch it should remove. Run 2 refuses the worktree orq made itself, and its Next line points at the resolved path. The queue view (`orq status`, `orq queue`) loses the worktree too, so an item that should resume waits for a person. spec-06 point 5 decides the rule: orq follows the symlink. The path orq builds and its resolved path count as the same worktree in every identity check, and lines print the path orq built. This item makes the code follow that rule. Its escape record, `docs/escapes/pr24-8caf67c1f4fc-F1.md`, is added on main after the merge.

Status: draft by Claude for the RED. Victor accepted every recommended default of the environment contract on 2026-12-09 (spec-06), and delegated the delivery of the 0.2 items autonomously (item 049's Status). So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: follow the symlink, as spec-06 point 5 decides (option A of the escape record). The port `Worktrees` gains one provided method, `resolve`, whose default returns the path unchanged. `GitCli` overrides it: the path's parent folder canonicalized, joined with the path's last part. Only the parent is resolved, never the last part.
- choice 2: a record is `W` when its path equals `W`, or when `resolve(<its path>)` equals `resolve(W)`. Both sides go through the same port, so the spelling the disk gives and the spelling git keeps cancel out (fact 14).
- choice 3: every identity check uses that test. In `run_in_worktree`: the "`W` holds another checkout" guard (item 017 choice 4 row 4), the reuse row (row 5), and `on_branch`, which steps 5, 7 and 8 use. In `orq status`'s read (`read_project`, item 028's Behavior step 9): which records are item worktrees. The last one is not named in the escape record; it was measured here to change the queue's decision (fact 7).
- choice 4: lines and refusals print the path orq built. That includes the locked and prunable refusals when the record is `W`, and the `worktree` that `orq status` and `orq pending` show. No line, refusal or JSON field gets a new text.
- choice 5: the `Fixes release:` line names `shipcraft-orchestrator-v0.2.0`. The path and the three comparisons come from 6bd71b6 (#24, `git blame` on `worktree.rs` 166 to 173, 300, 321 and 422 at a39c229), and the first tag that contains 6bd71b6 is `shipcraft-orchestrator-v0.2.0`. The `orq status` site came later, with b11222c (#41, first in v0.6.0); the line names the first release that shipped the defect. No `Reported at:` line: the notes give the recheck date (2026-12-09), not a time of first report.
- choice 6: the area is `worktree, status`. `worktree` names the rule. `status` is the module `read_project` lives in, as items 054 (choice 13) and 064 (choice 6) name areas after the module changed. No escape item 055 to 062 declares either, so they still run beside this one. Item 064 (`status, pending, cli`) edits `status.rs` too, so the queue runs it after or before this one, never beside it.
- choice 7: the GREEN changes product code only. The record and its table row are written by the orchestrating session in one docs-only commit on main after the merge (AGENTS.md's mechanical lane), as item 058 does. Item 056's GREEN was asked to write its record and left it out (dfec887 added it). Every escape item appends a row to the same table, and a row written on an item branch conflicts with the next one, which orq cannot rebase after the lock closes. Items 017 and 028 and spec-04 do not change: spec-06 point 5, already on main, is the rule that amends item 017's choice 2 and step 3 and item 028's Behavior step 9.
- choice 8: a dangling `<project>.orq` symlink stays as it is: git refuses the add, as before (fact 6, Limits).

The file is `docs/items/item-060-orq-dir-symlink.md`, so the branch is `item/060-orq-dir-symlink`. Run it with plain `orq run` (or a queue entry without `--draft`).

Sources. AGENTS.md (the `--fix` rule; format and lint), `.shipcraft/briefs/red.md` (two cases per rule; controls are fine), spec-04 (exit codes; refusals are three lines), spec-06 (environment contract): point 5 and its criterion 6, which this item enforces. ADR-004 and `architecture/blueprint.toml` (`[layers.core]` has no external dependency; the core does no file I/O). Item 017 (choices 2, 4, 6, 7 and 10; Behavior steps 3 to 8; `GitCli` as `Worktrees`; criteria 1 to 14, 21 and 22), item 028 (Behavior step 9, the worktree records; its core fakes), item 040 (choice 1 and (d): the `Fixes release:` line), item 023 (choice 4, area names), items 020, 056 and 058 (structure; an escape item's shape; the docs commit after the merge). The escape record `pr24-8caf67c1f4fc-F1`, the escapes README and the contract draft's point 5, in the notes repository. Code read on main 7e3ea91 and unchanged at dfec887 for every file this item changes (`git diff a39c229 main` touches only `status.rs`, by item 052): `crates/orq-core/src/worktree.rs` (whole file), `crates/orq-core/src/status.rs` (`read_project` 409 to 572), `crates/orq-core/src/queue.rs` (the planner's rows 2, 5 and 8), `crates/orq-adapter-git/src/lib.rs` (`project.canonicalize` 74, `Worktrees for GitCli` 556 to 660), `crates/orq-adapter-agent/src/lib.rs` (the session folder canonicalized, 293), `crates/orq-core/src/draft.rs` (`try_start` 307), `crates/orq-cli/src/main.rs` (`--notify` check 620, `item_lock` 730), and the locked tests named under "Locked cases the change could affect".

## Discovery card

- Problem:
  - With `<P>.orq` a symlink to another folder, `orq run <P> <item> --worktree` makes `W = <P>.orq/item-<id>`, and git lists it at `<elsewhere>/item-<id>`. orq never sees that record as `W`.
  - Run 1 with a refusal before any commit keeps `W` and the branch, and prints the kept line, where it should remove both (item 017 choice 6).
  - Run 2 refuses its own worktree: `orq refused: <B> is checked out in <elsewhere>/item-<id>`, and its Next line sends the person to that path.
  - After a merge, step 7 would keep `W` ("it is not on <B> at the merged head").
  - `orq status` does not list the worktree, so the queue says `branch <B> exists and has no worktree` and counts no work in progress.
  - The defect passed RED, GREEN and review of PR #24 and was found later by a probe.
- Success signal, with real git, only `git` on `PATH`:
  - Run 1 prints `orq: worktree <P>.orq/item-901 removed and item/901-readme-word deleted: …`, git lists one worktree, the branch is gone, and the symlink and its empty target stay.
  - With a kept worktree made through the symlink, the run prints `orq: worktree <P>.orq/item-901 reused for item/901-readme-word`, then the kept line, and never `is checked out in`.
  - Every line prints the path under `<P>.orq`.
  - `orq status` shows the worktree at `<P>.orq/item-<id>`, as with a real folder.
- Out of this item:
  - refusing a symlinked `<project>.orq` (spec-06 chose to follow it);
  - a setting for where worktrees live (spec-06, out of scope);
  - the base symlink (`refs/remotes/origin`, item 061) and every other escape;
  - draft worktrees (`<project>.orq/draft-<id>`, item 050), which compare no record (Limits);
  - a symlinked `<queue file>.orq` (spec-05's folder for locks and slot files; not an escape);
  - the notes repository's tables (the orchestrating session updates them after the merge).
- Process:
  - This item is delivered by `orq run`. orq reads the `Fixes release:` line and runs `shipcraft red --fix --fixes-release shipcraft-orchestrator-v0.2.0` (item 040). If the RED session locks the RED itself, it runs that exact command.
  - The stub is the provided method `Worktrees::resolve` in `crates/orq-core/src/worktree.rs`, written exactly as under Frozen interface. It is also the final code of that method. The RED commit holds the stub, the four new test files and the lock: `test: RED for item 060`. The RED uses exactly the four file names and the eleven function names under Acceptance criteria; if it cannot, it stops and reports. Before `shipcraft red`, the RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`. The RED writes no test that reads `docs/`.
  - The GREEN overrides `resolve` in `GitCli`, changes `run_in_worktree` and `read_project` as under Behavior, runs `cargo fmt` and clippy, and makes one commit. It changes nothing under `docs/`.
  - Before the merge, the orchestrating session runs criterion 12 (a); after the merge, it writes the docs commit and runs criterion 12 (b). Item 056's GREEN left its record out (dfec887); this is why the record is no longer the GREEN's job.

## Measured for this item

Checked on 2026-12-09 on macOS (Darwin 27.2.0) with the pinned toolchain 1.99.1 and git 2.54.0, in throwaway folders under the session's scratch folder, deleted afterwards. orq was built from `git archive` copies of a39c229 and of main 7e3ea91 into separate target folders. Nothing ran in the real checkout. No real agent, `shipcraft` or `gh` ran: `PATH` held only a link to `git`, so every inner run refused at `shipcraft` before any session.

Facts 2, 8, 10 and 11 were measured with an earlier version of this change: the same `GitCli::resolve`, and a one-sided core test (a record is `W` when its path is `W` or `resolve(W)`). The revision (choice 2, fact 14) makes the test symmetric and adds sub-cases to criteria 2, 5, 8 and 9. For a record git made through the current link, both tests give the same answer, so the outputs below stand; the new sub-cases were traced by hand against `worktree.rs`, not run.

1. The escape reproduces at a39c229 and on main 7e3ea91, with identical output (the record's script, under Docs). Run 1 prints the created line, then the kept line, then `orq refused: shipcraft is not installed or not on PATH`, exit 1. git then lists `<T>/P` and `<T>/elsewhere/item-901`, and the branch `item/901-readme-word` stays. Run 2 refuses with `orq refused: item/901-readme-word is checked out in <T>/elsewhere/item-901`, exit 1. `git worktree list --porcelain` prints the resolved path for a worktree added through the symlink. The main record's path is already resolved (`pwd -P` of the project), so only the `.orq` part differs.
2. On the fixed build, run 1 prints the created line and `orq: worktree <T>/P.orq/item-901 removed and item/901-readme-word deleted: the run left no commit there; follow the refusal's Next on main, not on item/901-readme-word, then run orq run <T>/P 901 --worktree`, exit 1. git lists one worktree, and the branch is gone. `<T>/P.orq` is still a symlink to `<T>/elsewhere`, and `<T>/elsewhere` is empty. Run 2 does the same again. With a relative link (`P.orq -> elsewhere`) the result is the same.
3. `git worktree remove <T>/P.orq/item-901` (the built path) removes the record git keeps at the resolved path. After it, `GitCli::remove`'s `remove_dir(<T>/P.orq)` fails on the symlink (ENOTDIR) and is ignored, so the link and its folder stay. `git worktree unlock` and `git worktree remove --force` with the built path work on a locked record, and `git worktree remove` with the built path drops a prunable record whose folder was deleted. So every command a line or a Next names works with the built path.
4. A worktree made by hand through the symlink (`git worktree add -b item/901-readme-word <T>/P.orq/item-901 main`): at a39c229 the run refuses with `is checked out in <T>/elsewhere/item-901`; on the fixed build it prints `orq: worktree <T>/P.orq/item-901 reused for item/901-readme-word`, then the kept line with the built path, then the `shipcraft` refusal.
5. Refusals before the add, through the symlink, at a39c229 and on the fixed build:
   - a locked record: the first line names `<T>/elsewhere/item-901` before, `<T>/P.orq/item-901` after; the Next commands follow the same path;
   - a prunable record (its folder deleted): the same;
   - a detached worktree at `W`: before, the add fails with `orq refused: git worktree add failed`, `Why: <T>/P.orq/item-901 already exists`; after, `orq refused: <T>/P.orq/item-901 is a worktree of a detached HEAD, not of item/901-readme-word`, item 017's row 4 refusal.
6. A dangling `<T>/P.orq` (a symlink to a missing folder): at a39c229 and on the fixed build, `orq refused: git worktree add failed`, `Why: exit 128: fatal: could not create leading directories of '<T>/P.orq/item-901/.git': No such file or directory`. git leaves the branch `item/901-readme-word` behind (item 017 fact 5). `resolve` gives the path unchanged there, since the parent cannot be canonicalized.
7. `orq status <q>` with a queue file whose Now holds `p1 901`, and a worktree made through the symlink: at a39c229 and at main it prints `now p1 901: waits for a person: branch item/901-readme-word exists and has no worktree`, `work in progress 0 of 2`, and `"worktree": null` in `--json`. On the fixed build: `waits for a person: its worktree has no journal row`, `work in progress 1 of 2: 901 (*)`, `"worktree": "<T>/P.orq/item-901"`. That is exactly what a real `P.orq` folder gives at main and on the fixed build. The planner reads these facts (`queue.rs` rows 5 and 8), so `orq queue` decides the same way as `orq status`.
8. With the earlier change, every test of `orq-core`, `orq-adapter-git` and `orq-arch` passed (495 cases), and every test of `orq-cli`, `orq-adapter-item-files`, `orq-adapter-shipcraft`, `orq-adapter-journal`, `orq-adapter-agent`, `orq-adapter-github` and `orq-adapter-notify` passed (452 cases, `--no-fail-fast`, the new files of criteria 10 and 11 among them). `cargo fmt --check` and clippy passed. The locked core fakes (`run_in_worktree.rs` and the status fakes) do not override `resolve`, so the default keeps their logs unchanged: with the default, `resolve(x) == resolve(W)` is `x == W`.
9. A full session through the link: item 017's criterion 21 flow (`run_worktree.rs`, `fresh_worktree_runs_all_tools_there_keeps_personal_work_and_removes_itself`), copied with `<project>.orq` a symlink and the fakes' checkout guard set to the resolved path. On the fixed build the green session, the PR, CI, review and the merge wait ran in `W`, the last line was `orq: worktree <W> removed; item/901-readme-word stays` with the built path, the link's target was empty after it, and git listed one worktree. At main the same case fails (the worktree is kept after the merge). It is not one of this item's cases: the two cases of criteria 10 and 11 cover the same comparisons without fakes.
10. The eleven cases were written in the scratch copy, in their earlier form. On the fixed build all passed. On main with only the stub, criteria 1 to 4, 6, 8, 10 and 11 failed, and criteria 5, 7 and 9 passed. With only `GitCli`'s `resolve` override deleted, criteria 8, 10 and 11 failed and the other eight passed.
11. The record's script, exactly as written under Docs, run with the a39c229 build printed exactly the block under "Observed at the pre-fix sha". With the fixed build it printed the removal line for both runs and one worktree.
12. Which code compares a worktree record with a path orq built: `worktree.rs` 300, 321 and 422, and `status.rs` 493 (476 at a39c229). The `orq status` check came with b11222c (#41), first in `shipcraft-orchestrator-v0.6.0`. Other uses of `<main>.orq` compare no record: `draft.rs` 314 passes the built path to `add_detached`, `head_at`, `git_dir_at` and `remove_forced`; `main.rs` 749 tests `is_dir()`, which follows the link; `main.rs` 620 already checks both the written and the resolved `.orq` for `--notify`. No type in `orq-cli/src` implements `Worktrees`; the CLI hands `GitCli` to `WorktreePorts::new` (main.rs 974) and `StatusPorts::new` (main.rs 1385) directly.
13. The tag exists in the clone: `git tag --contains 6bd71b6 --sort=v:refname` lists `shipcraft-orchestrator-v0.2.0` first. 6bd71b6 has one parent: PR #24 was squashed. `worktree` and `status` are valid area names under item 023's rules. From a39c229 to main dfec887, no commit touches `worktree.rs` or the git adapter.
14. The spelling git keeps is not the one `std::fs::canonicalize` gives. On macOS's default (case-folding) disk, with the folder `<T>/Elsewhere` and the link `<T>/P.orq -> <T>/elsewhere`, `git worktree add` through the link lists `<T>/elsewhere/item-1` (the link's text), while realpath(3), which `canonicalize` uses, gives `<T>/Elsewhere`. A reviewer measured the same for a folder name in NFC behind link text in NFD. So `R = resolve(W)` can differ from git's record even when both name the same folder; comparing `resolve` of both sides does not.

## Choices

1. Follow, through a provided port method.
   - spec-06 point 5 decides "follow" and names this item.
   - The core does no file I/O (no `std::fs` in `orq-core/src`; ADR-004's ports and adapters): the adapter resolves, the core compares.
   - A provided method keeps the port's promise "Never gains a required method". Every fake and the status port `ProjectGit` compile unchanged, and their default keeps every locked log as it is.
   - Rejected: canonicalizing each record's whole path. A prunable record has no folder to resolve, and it would follow a last part that is itself a link (choice 2).
   - Rejected: a `GitCli::resolve` that copies git's own spelling (a readlink per part) with a one-sided comparison. It is right only while it matches git's realpath in every form (relative targets, chains, `..`, loops), and it misses a record made from an older spelling of the link. Comparing both sides through one function needs no match with git.
2. Resolve the parent only.
   - spec-06's rule is about `<main checkout>.orq`, the folder. The worktree folder itself is made by git.
   - If `<P>.orq/item-<id>` itself were a symlink to another checkout of the branch, a full resolve would make that third checkout look like `W`. orq would then run there and remove it after the merge, which item 017 row 7 forbids. With the parent only, that link stays a different path. Row 7 refuses it (`<B> is checked out in <target>`) when the target is a worktree of `<B>`, and the add refuses it (`already exists`) otherwise, as today.
   - When the parent cannot be canonicalized (missing, dangling, a loop), `resolve` returns the path unchanged: git then makes a real folder, or refuses (fact 6).
3. `resolve(W)` once per run, right after the first list.
   - `W`'s parent exists when the person made the link. When it does not exist, git makes a real folder at `add`, and the built path is the real one, so a later resolve gives nothing new.
   - The result is kept (a private field of `Tree`; its name is free). Record paths are resolved when compared; how often is free.
   - The core tests pin `resolve:<W>` exactly once, between the first `list` and the next port call. Their fake logs only the calls with `W`.
4. A record is `W` when its path equals `W`, or `resolve(<its path>) == resolve(W)` (Status choice 2). Plain equality first keeps every locked case (records at the built path) as it is, with no resolve of a record. Resolving both sides makes the disk's spelling cancel out (fact 14). A prunable record's parent usually still exists, so it resolves too; when it does not, `resolve` returns it unchanged and plain equality decides.
5. Port calls keep the built path: `add`, `remove`, `worktree_git_dir`, and the `CheckoutRun`'s `dir`. git accepts it (fact 3), and `remove`'s `remove_dir(<parent>)` then leaves the link and its folder alone. Passing the resolved path to `remove` would delete the empty target folder and leave the link dangling.
6. Lines print the built path, as spec-06 says. A record that is `W` is printed as `W` in the locked and prunable refusals too, and its Next commands work (fact 3). A record that is not `W` is printed as git gives it, as today.
7. `orq status` takes the same rule. A record after the first whose file name is `item-<id>`, with a valid id, is an item worktree when its path equals `built = <main>.orq/<that file name>`, or `resolve(<its path>) == resolve(built)`. The item's `worktree` is `built`. Without this, the queue holds an item that should resume (fact 7), which is the same defect in a second reader.
8. The CLI cases run the real binary with `PATH` holding only `git`, as the escape's repro does. The inner run then refuses at `shipcraft` before any session, so no fake is needed, and the case shows the step 8 outcome directly. The project folder is `project with spaces`, as in item 017's cases.
9. The repository is public. The record has no local path, user name or session folder: the script makes its folder with `mktemp -d` and prints it as `<T>`.

## Behavior

### `Worktrees::resolve` (`orq-core`)

A provided method, the stub and the final code, exactly as under Frozen interface. Its default returns the path unchanged. No other trait, type or function in `orq-core` changes its signature.

### `GitCli` as `Worktrees` (`orq-adapter-git`)

`resolve(path)`: when `path` has a parent and a last part, and `std::fs::canonicalize(<parent>)` succeeds, the result is that canonical folder joined with the last part. Otherwise the result is `path` unchanged. It runs no git, writes nothing and never fails. The last part of the path is never followed. The other methods do not change.

### `run_in_worktree` (`orq-core`)

- Step 3 builds `W` as today. Right after the first `trees.list()` succeeds and gives a first record, it calls `trees.resolve(W)` once and keeps the result. No other call of `resolve` has `W` as its argument.
- "A record is at `W`" means: its path equals `W`, or `trees.resolve(<its path>)` equals the kept result. It is used in each of these, and nowhere else:
  - row 4: a record at `W` whose branch is not `B` is refused with item 017's texts, naming `W`;
  - row 5: a record with branch `B` at `W` is reused: `orq: worktree <W> reused for <B>`;
  - `on_branch`: the record of `W` with branch `B`, used for the start commit after the add (step 5), the merged head (step 7) and the start commit (step 8).
- Rows 2 and 3 (locked, prunable): when the record with branch `B` is at `W` (as above), `<its path>` in the refusal is `W`. Otherwise it is the record's path, as today.
- Row 6 (`root()`) and row 7 (another path, printed as git gives it) do not change.
- `add`, `remove`, `worktree_git_dir` and `CheckoutRun::dir` get `W`, as today. Every line and refusal prints `W`, never the resolved path.

### `orq status`'s read (`read_project`, `orq-core`)

Step 9: for each record after the first, take its last part. A record with no last part, or whose last part is not `item-<id>` with a valid id, is skipped, as today. Let `built` be `<main>.orq/<that last part>`. The record is an item worktree when its path equals `built`, or `git.resolve(<its path>)` equals `git.resolve(built)`. The first such record per id counts, as today. The item's `worktree()` is `built`. The run lock is probed through the record's path, as today. No other step changes. `orq status` text and JSON, `orq pending` and `orq queue` read it unchanged.

### Docs (after the merge, by the orchestrating session)

In one docs-only commit on main right after the merge (AGENTS.md's mechanical lane), the orchestrating session:
- writes `docs/escapes/pr24-8caf67c1f4fc-F1.md` with the text below, between the outer four-backtick fences, without the fences;
- appends this line as the last row of the table in `docs/escapes/README.md` (on main since dfec887), after every row already there:

```text
| [pr24-8caf67c1f4fc-F1](pr24-8caf67c1f4fc-F1.md): a symlinked `<project>.orq` breaks orq's recognition of its own worktree | a39c229a5727 | 8caf67c1f4fc | 20f5f504cb46 | wrong_result | shipcraft-orchestrator-v0.2.0 | item 060 |
```

The GREEN writes none of this.

`docs/escapes/pr24-8caf67c1f4fc-F1.md`:

````markdown
# pr24-8caf67c1f4fc-F1: a symlinked `<project>.orq` breaks orq's recognition of its own worktree

- Found by: a probe of PR #24 (`orq run --worktree`) at its head 8caf67c1f4fc (finding F1). It still reproduced at the PR's final head 20f5f504cb46.
- Pre-fix sha: a39c229a5727f1f4ba4aa7b54c2a1cbb35761d08 (main, rechecked on 2026-12-09).
- Shipped in: shipcraft-orchestrator-v0.2.0 (PR #24, squashed as 6bd71b6).
- Fixed by: item 060 (`docs/items/item-060-orq-dir-symlink.md`).
- Severity: wrong_result. Run 1 keeps a worktree and a branch it should remove; run 2 refuses the worktree orq made itself. Nothing crashes and no data is lost.
- Class: link (a symlinked folder in a path orq builds).

## Rule

spec-06, point 5: orq follows a symlinked `<main checkout>.orq`. The path orq builds and its resolved path count as the same worktree in every identity check (reuse, removal after a refusal or a merge, the "checked out in" check). Lines and refusals print the path orq built. Item 017, choice 6: after a refusal, orq removes the worktree and the branch this run made when nothing was committed there.

## Reproduction

Build `orq` at the pre-fix sha in a separate copy, so your own checkout and target folder stay as they are: `git worktree add --detach <tmp>/pre a39c229a5727f1f4ba4aa7b54c2a1cbb35761d08`, then in `<tmp>/pre` run `CARGO_TARGET_DIR=<tmp>/target cargo build --locked -p orq-cli`. The toolchain is the one `rust-toolchain.toml` pins (1.99.1). The first build needs crates.io; with the registry already cached, add `--offline`. Afterwards, `git worktree remove --force <tmp>/pre` drops that copy from your checkout's worktree list.

Then run this script with the binary's path (`<tmp>/target/debug/orq`), absolute or relative to the folder you run it from. It needs `git` on `PATH`, and gives orq only `git`: no `shipcraft`, `gh` or agent runs. It runs real `git` and no fake: the defect is in how git records the path, so a fake git cannot show it.

```sh
#!/bin/sh
# Usage: repro.sh <path to a built orq binary, absolute or relative to the current folder>
ORQ=${1:?usage: repro.sh <orq binary>}
case $ORQ in /*) ;; *) ORQ=$(pwd)/$ORQ ;; esac
[ -x "$ORQ" ] || { echo "repro: $ORQ is not an executable orq binary" >&2; exit 2; }
GIT=$(command -v git) || { echo "repro: git is not on PATH" >&2; exit 2; }
T=$(mktemp -d); T=$(cd "$T" && pwd -P) || exit 1
mkdir -p "$T/tools" "$T/home" "$T/elsewhere" "$T/P/docs/items"
ln -s "$GIT" "$T/tools/git"
export HOME="$T/home" XDG_CONFIG_HOME="$T/home" GIT_CONFIG_NOSYSTEM=1
g() { git -c user.name=t -c user.email=t@t -c init.defaultBranch=main -C "$T/P" "$@"; }
g init -q
printf '[roles]\nred = "codex"\ngreen = "claude"\n' > "$T/P/.shipcraft.toml"
printf '# Item 901: Fix a word in the README\n\nLane: mechanical\n' > "$T/P/docs/items/item-901-readme-word.md"
printf 'teh word\n' > "$T/P/README.md"
g add -A; g commit -qm baseline
# <project>.orq is a symlink to another folder. PATH holds only git, so the inner run
# refuses at shipcraft before any session, and the worktree gets no commit.
ln -s "$T/elsewhere" "$T/P.orq"
run() { env -i HOME="$T/home" PATH="$T/tools" TMPDIR="$T" "$ORQ" run "$T/P" 901 --worktree 2>&1 | sed "s#$T#<T>#g"; }
echo '--- run 1'; run
echo '--- after run 1: worktrees and branches'
g worktree list --porcelain | sed -n "s#^worktree $T#<T>#p"; g branch --list 'item/*' --format='%(refname:short)'
echo '--- run 2'; run
cd / && rm -rf "$T"
```

## Observed at the pre-fix sha

`<T>` is the folder `mktemp -d` made, with symlinks resolved. Both runs exit 1.

```text
--- run 1
orq: worktree <T>/P.orq/item-901 created for item/901-readme-word from main
orq: worktree <T>/P.orq/item-901 kept for item/901-readme-word; run the Next line's commands in <T>/P.orq/item-901 (git switch main fails there), then go on with orq run <T>/P 901 --worktree; to start over, once no orq run or session uses it: git worktree remove <T>/P.orq/item-901 && git branch -D item/901-readme-word (this drops every commit on item/901-readme-word)
orq refused: shipcraft is not installed or not on PATH
Why: orq reads the project's state through Shipcraft and could not start it
Next: install Shipcraft or put it on PATH, then run again
--- after run 1: worktrees and branches
<T>/P
<T>/elsewhere/item-901
item/901-readme-word
--- run 2
orq refused: item/901-readme-word is checked out in <T>/elsewhere/item-901
Why: orq run --worktree runs an item in the project checkout given or in its own worktree <T>/P.orq/item-901, never in another checkout
Next: run orq run <T>/elsewhere/item-901 901 --worktree to go on there, or switch <T>/elsewhere/item-901 to another branch, then run orq run <T>/P 901 --worktree again
```

`orq status` at the pre-fix sha loses the worktree too: with a Now entry for item 901 and its worktree made through the link, it prints `now p1 901: waits for a person: branch item/901-readme-word exists and has no worktree` and `work in progress 0 of 2`, where a real `P.orq` folder gives `its worktree has no journal row` and `1 of 2`.

## Expected

The same as with a real `P.orq` folder. Run 1 removes what it made, and run 2 does the same again:

```text
--- run 1
orq: worktree <T>/P.orq/item-901 created for item/901-readme-word from main
orq: worktree <T>/P.orq/item-901 removed and item/901-readme-word deleted: the run left no commit there; follow the refusal's Next on main, not on item/901-readme-word, then run orq run <T>/P 901 --worktree
orq refused: shipcraft is not installed or not on PATH
Why: orq reads the project's state through Shipcraft and could not start it
Next: install Shipcraft or put it on PATH, then run again
--- after run 1: worktrees and branches
<T>/P
```

A worktree kept under the link is reused: `orq: worktree <T>/P.orq/item-901 reused for item/901-readme-word`.

## Root cause

At the pre-fix sha, `crates/orq-core/src/worktree.rs` lines 166 to 173 build `W` as the main record's path plus `.orq/item-<id>`, without resolving symlinks. `git worktree add` (`crates/orq-adapter-git/src/lib.rs` 604 and 607) records the worktree's real path, so `git worktree list` gives the resolved one. Every check that a record is `W` compares the two paths byte for byte:
- `worktree.rs` 300, the "`W` holds another checkout" guard, never fires;
- `worktree.rs` 321, the reuse row, never matches, so run 2 falls to the "is checked out in" refusal (324 to 338);
- `worktree.rs` 422, `on_branch`: the start commit after the add is unknown, so step 8 prints the kept line instead of removing `W` (run 1), and step 7 would keep `W` after a merge;
- `worktree.rs` 269 prints the resolved path in the locked and prunable refusals;
- `crates/orq-core/src/status.rs` 476, `read_project`: a record counts as an item worktree only when its parent is the built `.orq` folder, so `orq status` and `orq queue` lose it.

A project path given through a symlink is not affected: git returns the main record's path resolved, so only the `.orq` part, which orq composes itself, differs.

## Fix

The port `Worktrees` gains a provided method `resolve(&Path) -> PathBuf` whose default returns the path. `GitCli` overrides it: the path's parent canonicalized, joined with its last part, or the path itself when the parent cannot be canonicalized. `run_in_worktree` calls it once on `W`; a record is `W` when its path is `W`, or when `resolve` of its path equals `resolve(W)`. Resolving both sides makes the disk's spelling of a folder name, which can differ from the spelling git keeps from the link's text, cancel out. `read_project` uses the same test for `<main>.orq/<last part>`. Lines keep printing `W`.

The tests are `crates/orq-core/tests/run_in_worktree_symlink.rs`, `crates/orq-core/tests/status_symlink.rs`, `crates/orq-adapter-git/tests/git_worktree_resolve.rs` and `crates/orq-cli/tests/run_worktree_symlink.rs`.

## Reverting for a benchmark

The pre-fix sha gives the reproduction only: the new test files do not compile there, since `Worktrees::resolve` does not exist. For the tests, on a copy of the repository after the fix, delete `GitCli`'s `resolve` override, so the trait's default returns the path unchanged. Then `resolve_follows_a_symlinked_parent_as_git_records_it`, `symlinked_orq_folder_run_removes_its_worktree_and_branch` and `symlinked_orq_folder_kept_worktree_is_reused` fail, and the reproduction prints the observed text again. Reverting the core comparisons too (keeping the trait's method and its default) also fails `fresh_worktree_left_no_commit_is_removed_with_its_branch`, `resolved_record_is_reused_and_removed_after_the_merge`, `resolved_record_with_another_branch_or_detached_head_is_refused_as_w`, `locked_or_prunable_resolved_record_is_named_as_w` and `worktree_listed_at_the_resolved_folder_is_the_items_worktree`. A one-sided core comparison (a record is `W` when its path is `W` or `resolve(W)`) fails `resolved_record_is_reused_and_removed_after_the_merge` only. These three are controls and still pass: `another_checkout_beside_the_resolved_folder_is_still_refused`, `only_item_folders_under_the_built_or_resolved_folder_count` and `resolve_keeps_a_path_whose_parent_is_real_missing_dangling_or_a_loop`.
````

## Limits and open points for later items (not tested here)

- Files this item shares with other items that may run beside it under `orq queue`:
  - `crates/orq-core/src/worktree.rs` with item 059 (E5, `Area: run, branch`), which changes the `git worktree add -b` refusal in `Tree::add`. This item changes `row`, `on_branch` and the `Tree` fields, not `add`; the hunks are apart, but whichever merges second may need a rebase.
  - `crates/orq-core/tests/run_in_worktree.rs` is changed in place by item 059 (its criterion 13 (f)). This item only copies its helpers into a new file, so neither breaks the other's lock; a RED that starts after 059 merged copies 059's version.
  - `crates/orq-adapter-git/src/lib.rs` with item 055 (E1, `Area: signal`), which adds `with_stop` to `GitCli` and so a field to the struct literal in `worktree_git_dir` (627 to 631), in the same `impl Worktrees for GitCli` block; with item 061 (E7, the base fetch, 730 to 783); and with item 059 only if its GREEN touches `GitCli::add`. This item adds one method at the end of that `impl` block.
  - `crates/orq-core/src/status.rs` with item 064 (`Area: status, pending, cli`), which adds `gather_unlisted` and text-view changes there. The shared area `status` keeps the two apart in the queue.
  - `docs/escapes/README.md`: not edited on this branch (Status choice 7), so no conflict with the other escape items.
- A dangling `<project>.orq` keeps today's behavior: git refuses the add, and the branch stays behind (fact 6). That is item 017's fact 5 and spec-06 point 2 (item 059), not this rule.
- `<project>.orq/item-<id>` itself a symlink is not followed (choice 2). A checkout of `<B>` behind it is refused by row 7 (`<B> is checked out in <target>`), and any other target is refused by the add (`already exists`), as today.
- A `<project>.orq` link retargeted after the worktree was made: git's record keeps the old target's path. When the old and new targets are different folders, the record is not `W`, and row 7 refuses `<B> is checked out in <old target>`. Not measured.
- A `<project>.orq` link whose target lies inside the main checkout (or under its git dir) is followed too. git makes a nested worktree there; the main checkout then lists the target folder as untracked, a later old-layout run refuses `the working tree has changes`, and sessions in `W` see the project's files on upward lookups (item 017 fact 14). A reviewer measured that `git worktree add` through such a link exits 0 and `git status --porcelain` in the project prints `?? inner/`. spec-06 point 5 does not refuse it. The write-set item of point 3 decides whether to refuse it.
- Draft worktrees (`<project>.orq/draft-<id>`, item 050) compare no record (fact 12). Through a symlink, git gets the built path and resolves it itself. Not measured with a draft session.
- `orq status` probes `W`'s run lock through the record's path, as today. Both paths give the same git dir.
- Point 3's write set (spec-06) will list `<main checkout>.orq/item-<id>`. With this item, a write there through the link lands in the link's target. That follow-up item decides how the list names it.
- `resolve` is a provided method: any later type that wraps `GitCli` as `Worktrees` must forward it, or the escape comes back with no compile error. Only `GitCli` implements the port in product code today (fact 12). `orq status` through the binary with a linked `.orq` is measured (fact 7), not locked; criteria 10 and 11 lock the run path through the binary.
- The notes repository's escapes table and planned-items table get this item's number and, after the merge, its sha. The orchestrating session does that, outside this repository.
- Live check: none needed. Every tool orq starts in `W` gets the resolved folder: the agent adapter canonicalizes the session folder (`crates/orq-adapter-agent/src/lib.rs` 293), git's adapter canonicalizes its project (`crates/orq-adapter-git/src/lib.rs` 74), and a child's working folder is always the physical one. So `shipcraft`, its hook and the sandboxes see what they see with a real folder. Fact 9 ran a whole session through the link with fakes, and criteria 10 and 11 run the real binary with real git.

## Frozen interface

One provided method is added to an existing port. Nothing else is added, renamed or changed in a signature. The stub the RED writes is this method, in `crates/orq-core/src/worktree.rs`, as the last method of `Worktrees`, after `holds`:

```rust
// orq-core (crates/orq-core/src/worktree.rs)
/// Port: the repository's worktrees. Never gains a required method.
pub trait Worktrees {
    fn list(&self) -> Result<Vec<WorktreeEntry>, ToolError>;
    fn add(&self, path: &Path, branch: &str, from: Option<&str>) -> Result<(), ToolError>;
    fn remove(&self, path: &Path) -> Result<(), ToolError>;
    fn worktree_git_dir(&self, path: &Path) -> Result<PathBuf, ToolError>;
    fn delete_branch(&self, branch: &str, at: &Sha) -> Result<(), ToolError>;
    fn holds(&self, branch: &str, path: &str) -> Result<bool, ToolError>;
    /// Item 060: `path` with its parent folder's symlinks resolved, joined with its last part,
    /// which is never followed; `path` unchanged when the parent cannot be resolved. Two paths
    /// name the same worktree folder when their results are equal. Never fails and runs no git.
    /// The default is `path`.
    fn resolve(&self, path: &Path) -> PathBuf {
        path.to_path_buf()
    }
}

// unchanged, used by the tests
pub fn run_in_worktree(
    project: &str,
    item: &str,
    base: &str,
    ports: &WorktreePorts<'_>,
    progress: &mut dyn FnMut(&str),
) -> Result<ItemRun, Refusal>;
pub fn gather_project(project: &QueueProject, ids: &[&str], ports: &StatusPorts<'_>) -> ProjectView;
impl ItemStatus {
    pub fn worktree(&self) -> Option<&Path>;
    pub fn run_lock(&self) -> Option<&RunHolder>;
    pub fn facts(&self) -> ItemFacts;
}

// orq-adapter-git (crates/orq-adapter-git/src/lib.rs)
impl orq_core::Worktrees for GitCli {
    /* the six methods, unchanged */
    fn resolve(&self, path: &Path) -> PathBuf; // the parent canonicalized, joined with the last part; else `path`
}
```

Only `resolve` is added. The six existing methods and their doc comments stay byte for byte; the block above leaves those comments out.

The binary: `orq run <project> <item> --worktree`, unchanged. Its lines and refusals are item 017's, unchanged, with `<W>` the path orq built.

## Acceptance criteria (countable)

Criteria 1 to 11 are each one `#[test]` function, with the name given. Criterion 12 has no test: the RED writes no test that reads `docs/`; the orchestrating session runs its commands. "Fails at the base" marks a case that must fail on main with only the stub; "control" marks a case that passes before and after.

### In `orq-core`: `run_in_worktree` (`crates/orq-core/tests/run_in_worktree_symlink.rs`)

A new file. Its helpers are copied from the locked `crates/orq-core/tests/run_in_worktree.rs` and keep only what this file uses (clippy runs with `-D warnings`): the constants `P`, `W`, `G`, `B`, `IP`, `C`, `H`, `M`, `U`, and `sha`, `spec`, `done`, `refusal`, `entry`, `main_tree`, `trees`, `q`, `pop`, `or`, the `Fake` with its trait impls, `lines`, `start`, `made`, `inner`, `reused`, `locked`, `gone`, `join` and `refuse_before`. Four changes, and no other:
- two new constants: `const R: &str = "/disk/orq/item-002";`, the path git lists for `W`, and `const S: &str = "/DISK/orq/item-002";`, the same folder spelled as a link's text (fact 14);
- `trees(h)` gives `vec![main_tree(), entry(R, B, h)]` (git's view lists `R`, never `W`);
- `impl Worktrees for Fake` gains `resolve`: when the path is `Path::new(W)` it logs `resolve:<W>`; it returns `R` for `W` and for `S`, and the path unchanged otherwise (so `resolve(R)` is `R`). It logs no other call;
- `start()` gives `load:002`, `root`, `list`, `resolve:<W>`. It must keep `resolve:<W>`: that line pins choice 3.

So `made(..)`, `reused()`, `locked()` and `gone()` keep `W` in every `add`, `remove`, `git_dir`, `run` and `say:` entry.

At the base, each failing case below fails on its result or its log. In the log, the first difference is the missing `resolve:<W>` line (the core never calls it); past that line, the log differs as named. Both are this item's change.

1. `fresh_worktree_left_no_commit_is_removed_with_its_branch` (run 1). `Fake::fresh()` with lists `[main]`, `trees(C)`, `trees(C)` and the run `Err(refusal())`. The result is `Err(refusal())`, and the log is exactly `made(false)`, then `locked()`, then `list`, `remove:<W>`, `release`, `delete_branch:<B>:<C>`, `say:orq: worktree <W> removed and <B> deleted: the run left no commit there; follow the refusal's Next on main, not on <B>, then run orq run <P> 002 --worktree`. Fails at the base (the start commit is unknown, so the log ends with the kept line).
2. `resolved_record_is_reused_and_removed_after_the_merge` (run 2, and step 7). For each `p` of `R`, `W` and `S` (git lists the worktree at the resolved path; at the built path; or at the link's spelling of the same folder): `Fake::reused()` with lists `[main_tree(), entry(p, B, C)]`, `[main_tree(), entry(p, B, H)]` and run `Ok(done())`. The result is `Ok(done())`, and the log is exactly `reused()`, then `locked()`, then `gone()`. Fails at the base (for `R` and `S`: `is checked out in <p>`; for `W`: only the `resolve:<W>` line). A one-sided comparison (path equals `W` or `resolve(W)`) fails the `S` pass.
3. `resolved_record_with_another_branch_or_detached_head_is_refused_as_w` (row 4, boundary of 2). For each of `entry(R, "other", C)` (name `other`) and `WorktreeEntry::new(Path::new(R)).with_head(sha(C))` (name `a detached HEAD`), with the one list `[main_tree(), that record]`: `refuse_before` with `<W> is a worktree of <name>, not of <B>`, `orq makes item 002's worktree at <W>, and git keeps that folder for another checkout`, and `keep or move any work in <W> (git -C <W> status, git -C <W> log), then run git worktree remove <W> and orq run <P> 002 --worktree again`. Fails at the base (the run goes on to the add, and the fake's lists run out).
4. `locked_or_prunable_resolved_record_is_named_as_w` (rows 2 and 3, boundary of 2). (a) The list `[main_tree(), entry(R, B, C).with_locked("initializing")]`: `refuse_before` with item 017's locked texts, `<its path>` being `W`: `the worktree of <B> is locked (initializing): <W>`, `git refuses to remove or reuse a locked worktree, and the reason initializing means a git worktree add was cut short`, `if the reason is initializing, run git worktree unlock <W> && git worktree remove --force <W> (<B> and its commits stay), then run orq run <P> 002 --worktree again; otherwise ask whoever locked it`. (b) The list `[main_tree(), entry(R, B, C).with_prunable()]`: `the worktree of <B> is gone: <W>`, `its folder was deleted, and git still lists it, so git refuses to check <B> out anywhere else`, `run git worktree remove <W> (the folder is already gone; it drops only this record, and <B> and its commits stay), then run orq run <P> 002 --worktree again`. Fails at the base (the texts name `R`).
5. `another_checkout_beside_the_resolved_folder_is_still_refused` (control, boundary of 2 and 3). For each `x` of `/disk/orq/item-002-copy`, `/disk/orq`, `/disk/other/item-002` and `/work/project.orq.old/item-002` (the last two have the same last part as `W` and `R`, in another folder), with the one list `[main_tree(), entry(x, B, C)]`: `f.run()` equals the refusal `<B> is checked out in <x>` / `orq run --worktree runs an item in the project checkout given or in its own worktree <W>, never in another checkout` / `run orq run <x> 002 --worktree to go on there, or switch <x> to another branch, then run orq run <P> 002 --worktree again`, and no logged line starts with `add:` or `run:`. A record is `W` only by its whole path or its resolved one, never by its last part or its parent alone. It compares the result, not the whole log, so it passes at the base.

### In `orq-core`: `orq status`'s read (`crates/orq-core/tests/status_symlink.rs`)

A new file. Its helpers are copied from the locked `crates/orq-core/tests/status_view.rs` and keep only what this file uses: `t`, `rh`, `Log`, `Git` with its four trait impls, `Journal`, `Runs`, `Locks`, `Items`, `Fakes` (`new`, `ports`, `project`, `gather`), `ids` and `it`. Two changes:
- `Git` gains a field `link: Option<PathBuf>`, set to `Some("/disk/p1".into())` in `Fakes::new`: the folder `/w/p1.orq` is a link to `/disk/p1`;
- `impl Worktrees for Git` gains `resolve`: for a path whose parent is exactly `/w/p1.orq`, with `link` `Some(l)`, it returns `l` joined with the path's last part; otherwise the path unchanged. It logs nothing.

A new helper `listed(f, paths)` sets `f.git.list` to the main record `/w/p1` with branch `main`, then one record per path with the branch `item/<the text after the last "item-">-w`.

6. `worktree_listed_at_the_resolved_folder_is_the_items_worktree`. `let mut f = Fakes::new("p1");`, `listed(&mut f, &["/disk/p1/item-907"])`, and `f.runs.answers` maps `/w/p1/.git/worktrees/item-907` to `Ok(Some(rh("/w/p1/.git/worktrees/item-907", 4545, "907")))`. `f.gather(&[])`: `ids` is `["907"]`, `worktree()` is `Some(Path::new("/w/p1.orq/item-907"))` (the built path), `run_lock()` is that holder, and `facts()` equals `ItemFacts::new("907").with_worktree().with_run_lock()`. Fails at the base (`ids` is empty).
7. `only_item_folders_under_the_built_or_resolved_folder_count` (control, boundary of 6). (a) `let mut f = Fakes::new("p1");`, `listed(&mut f, &["/disk/other/item-908", "/w/p1.orq/item-909", "/disk/p1/item-Bad"])`: `ids` is `["909"]`, and its `worktree()` is `/w/p1.orq/item-909`. (b) `Fakes::new("p1")` with `f.git.link = None`, and `listed(&mut f, &["/disk/p1/item-907"])`: `ids` is empty.

### In `orq-adapter-git` (`crates/orq-adapter-git/tests/git_worktree_resolve.rs`)

A new file, with `support` from `fixtures/run_support.rs` (as `git_worktrees.rs`) and the `adapter` helper of `git_worktrees.rs` built on `c.project`. `std::os::unix::fs::symlink` makes the links. `c.root` is canonical.

8. `resolve_follows_a_symlinked_parent_as_git_records_it`. After `c.baseline()`: `<root>/elsewhere` is a folder, `<root>/project with spaces.orq` is a symlink to it (absolute target), and `<root>/rel.orq` is a symlink with the relative target `elsewhere`. `resolve(<root>/project with spaces.orq/item-9)` and `resolve(<root>/rel.orq/item-9)` each equal `<root>/elsewhere/item-9` (no `item-9` exists yet). Then `git worktree add -b item/9-x '<root>/project with spaces.orq/item-9' refs/heads/main` in the project: `list()` has two records, the second's path is `<root>/elsewhere/item-9`, and `resolve(<that path>)` equals `resolve(<the built path>)`. Then, only when `fs::symlink_metadata(<root>/ELSEWHERE)` succeeds (the disk folds case, as macOS's default does; skipped elsewhere): `<root>/upper.orq` is a symlink to `<root>/ELSEWHERE`, and `git worktree add -b item/8-x '<root>/upper.orq/item-8' refs/heads/main`; the record with branch `item/8-x` has the path `<root>/ELSEWHERE/item-8` (git keeps the link's spelling), and `resolve` of it and `resolve(<root>/upper.orq/item-8)` both equal `<root>/elsewhere/item-8`. Fails at the base (the default returns the built path).
9. `resolve_keeps_a_path_whose_parent_is_real_missing_dangling_or_a_loop` (control, boundary of 8). Make the folder `<root>/target` first. `<root>/real.orq` is a folder holding `item-7`, a symlink to `<root>/target` (a live link to an existing folder); `<root>/dangling.orq` is a symlink to the missing `<root>/missing`; `<root>/loop.orq` is a symlink to itself. Each of `<root>/real.orq/item-9`, `<root>/real.orq/item-7` (the last part is never followed), `<root>/none.orq/item-9` (its parent does not exist), `<root>/dangling.orq/item-9` and `<root>/loop.orq/item-9` resolves to itself.

### In `orq-cli` (`crates/orq-cli/tests/run_worktree_symlink.rs`)

A new file, with `support` from `fixtures/run_support.rs`. A helper `setup(name)` makes a `Case`, runs `c.init()`, writes `.shipcraft.toml` from `fixtures/shipcraft.toml`, `docs/items/item-901-readme-word.md` from `fixtures/item-901-readme-word.md` and `README.md` (`teh word\n`), commits them as `baseline`, makes `<root>/tmp` and the folder `<root>/elsewhere`, and makes `<root>/project with spaces.orq` a symlink to `<root>/elsewhere`. `W` is `<root>/project with spaces.orq/item-901` and `B` is `item/901-readme-word`. `invoke` builds `env!("CARGO_BIN_EXE_orq")` through `c.clean_command(.., &c.project)`, with `PATH` set to `<root>/tools` only (the link to git), `TMPDIR` `<root>/tmp`, `ORQ_SESSION` removed, and the arguments `run <project> 901 --worktree`. It runs that command through a copy of the `Guard` / `run_child` helper of `crates/orq-cli/tests/run_worktree.rs` (keeping only what it uses), so a hang ends in a timeout. `MISSING` is the stderr `orq refused: shipcraft is not installed or not on PATH\nWhy: orq reads the project's state through Shipcraft and could not start it\nNext: install Shipcraft or put it on PATH, then run again\n`. `records()` is the list of paths after `worktree ` in `git worktree list --porcelain`.

10. `symlinked_orq_folder_run_removes_its_worktree_and_branch` (run 1). Exit 1; stderr equals `MISSING`; stdout equals exactly `orq: worktree <W> created for <B> from main\norq: worktree <W> removed and <B> deleted: the run left no commit there; follow the refusal's Next on main, not on <B>, then run orq run <project> 901 --worktree\n`. Then `records()` is `[<project>]`, `git branch --list <B>` prints nothing, `fs::read_link(<root>/project with spaces.orq)` is `<root>/elsewhere`, and `<root>/elsewhere` is a folder (`is_dir()` and not `is_symlink()`) whose `fs::read_dir` yields no entry. Fails at the base (the kept line).
11. `symlinked_orq_folder_kept_worktree_is_reused` (run 2). Before the run, `git worktree add -b <B> <W> refs/heads/main` in the project (through the link). Exit 1; stderr equals `MISSING`; stdout equals exactly `orq: worktree <W> reused for <B>\n` followed by item 017's kept line for `W` and a newline: `orq: worktree <W> kept for <B>; run the Next line's commands in <W> (git switch main fails there), then go on with orq run <project> 901 --worktree; to start over, once no orq run or session uses it: git worktree remove <W> && git branch -D <B> (this drops every commit on <B>)\n`. Then `records()` is `[<project>, <root>/elsewhere/item-901]`, and `git show-ref --verify refs/heads/<B>` succeeds. Fails at the base (`is checked out in <root>/elsewhere/item-901`, stdout empty).

### Docs (no test; the orchestrating session checks it)

12. (a) On the PR's head, before the merge:
    - `git diff --name-only <base>...HEAD -- docs/` prints nothing (the GREEN wrote no docs; Status choice 7).
    - `grep -c 'fn resolve(&self, path: &Path) -> PathBuf' crates/orq-core/src/worktree.rs crates/orq-adapter-git/src/lib.rs` prints `crates/orq-core/src/worktree.rs:1` and `crates/orq-adapter-git/src/lib.rs:1`.

    (b) On main, after the docs commit:
    - `docs/escapes/pr24-8caf67c1f4fc-F1.md` equals, byte for byte (`diff`), the block under Behavior: the lines inside the four-backtick fence that follows its name, without the fences.
    - ``grep -c '^| \[pr24-8caf67c1f4fc-F1\]' docs/escapes/README.md`` prints 1, that line equals the row under Behavior, and it is the table's last row.
    - `grep -rnE '/Users/|/home/|/private/|/var/folders/|/tmp/|~/' docs/escapes/pr24-8caf67c1f4fc-F1.md` prints nothing.
    - The record's `sh` block, saved to a file, passes `sh -n`.

### Locked cases the change could affect

None changes, and none is expected to fail (fact 8):
- `crates/orq-core/tests/run_in_worktree.rs` (item 017 criteria 1 to 14), `run_in_worktree_nested.rs` and `run_in_worktree_paths.rs`: their fakes do not override `resolve`, so `resolve(x) == resolve(W)` is `x == W`, and every logged call stays as it is.
- `crates/orq-adapter-git/tests/git_worktrees.rs` (item 017 criteria 15 to 20): no method they call changes.
- `crates/orq-cli/tests/run_worktree.rs`, `run_worktree_paths.rs` and `run_merge_wait_worktree.rs`: `<project>.orq` is a real folder there, so the resolved path is the built one.
- `crates/orq-core/tests/status_view.rs`, `status_card.rs` and `status_base.rs` (item 028 and later): records at the built path still count, others still do not, and `worktree()` is the record's path there, which is the built path. `crates/orq-cli/tests/status.rs`, `status_card.rs`, `status_stale_base.rs` and `pending.rs`: real folders.
- Every other implementor of `Worktrees` in tests (draft and status fakes, `draft_rows_readers.rs`): the provided default.
- `crates/orq-adapter-item-files/tests/item_areas.rs` (item 023 criterion 10) and `item_shipped_fix.rs` load every `docs/items/*.md`, this file among them: its `Area:` line names valid areas and its `Fixes release:` line a well-formed tag.
- `orq-arch`'s blueprint case: no crate and no dependency is added.

Which case is which rule's boundary (red.md's "two cases per rule"): the rule "a record whose path or resolved path matches `W` is `W`" has criteria 1 and 2 as its ordinary cases, 3 and 4 as its boundaries, and 5 as the control that another path, even with `W`'s last part, is still another checkout. The rule "`GitCli::resolve` resolves the parent only" has criterion 8 and its control 9. The rule "`orq status` counts a worktree under the resolved folder" has criterion 6 and its control 7. Criteria 10 and 11 are the escape's two runs end to end.

## Expected size

11 new test cases (criteria 1 to 11, one function each), at most 12. No locked case changes. Eight fail at the base (criteria 1, 2, 3, 4, 6, 8, 10 and 11); three are controls (5, 7 and 9).

Budget per criterion: criteria 1 to 11, 1 case each (11); 1 case of slack, only for a split the RED must report.

Lines, predicted (from the scratch copy of the earlier version, after `cargo fmt`, plus the revision):
- product code (the split rule counts these): `worktree.rs` about 30 (the method 4, the field and `is_w` 12, the comparisons and the display 14; criteria 1 to 5), `status.rs` about 25 (criteria 6 and 7), `orq-adapter-git` `lib.rs` 9 (criteria 8 to 11). About 65 lines; at 1.44x, about 95. Far under the 1,000-line split rule.
- tests: about 310 lines in `run_in_worktree_symlink.rs` (criteria 1 to 5, the copied fake included), about 300 in `status_symlink.rs` (criteria 6 and 7, the copied fakes included), about 85 in `git_worktree_resolve.rs` (criteria 8 and 9) and about 150 in `run_worktree_symlink.rs` (criteria 10 and 11, the copied `Guard` / `run_child` included).
- docs, after the merge: about 125 lines in the record and 1 table row (criterion 12).

About 1,010 lines in all. The 1.44x factor and the 1,000-line split rule apply to product lines only (about 95 here); tests and docs are not counted. If the RED cannot cover a criterion within 12 cases, it stops before `shipcraft red` and reports.
