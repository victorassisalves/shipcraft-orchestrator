# Item 017: `orq run --worktree` runs each item in its own git worktree (0.1 Pilot)

Status: draft by Claude for the RED, revised after four reviews (contract, testability, interface, failure modes). Victor delegated the delivery of the 0.1 items (2026-12-06). So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the worktree is opt-in. `orq run <project> <item> --worktree` turns it on. Without the flag, `orq run` works exactly as today. The usage line does not change in this item. A later item makes the worktree the default and changes the locked binary tests that assume the old layout (fact 16).
- choice 2: the worktree lives beside the main checkout, at `<main checkout>.orq/item-<id>`. It does not live under `.git`, and there is no setting for it yet. orq writes no marker of its own in the worktree: the path is the only sign that orq made it (choice 7).
- choice 3: a fresh item's worktree is made with `git worktree add -b`. So the branch exists before the run starts, and the run prints item 013's resume line (`orq: resuming item <id> at red on <branch>`, or `at green` on the mechanical lane) where a run in the project prints `orq: branch <branch> created from main`.
- choice 4: the item's branch checked out in the project checkout itself (the old layout) is adopted: the run goes on there, as today, and orq removes nothing. The branch checked out in any other checkout is refused. An existing item branch with no checkout gets a new worktree (choice 4, row 8); without the flag, item 013 refuses that case with `git switch <branch>`.
- choice 5: no second run lock on the project. Two runs of one item meet in the worktree's lock.
- choice 6: when the run refuses and this run made the worktree, and nothing was committed in it, orq removes the worktree. It also deletes the branch, when this run made the branch, with `git update-ref -d` at the commit the branch started at.
- choice 7: after the merge, orq removes its worktree and keeps the branch. The removal also deletes the worktree's ignored files (for example `target/` or an ignored `.env`) and its git dir (Shipcraft's `ci.log`, orq's `session.json`). orq does not list them first. The empty `<main checkout>.orq` folder goes with the last worktree in it.
- choice 13: the item file is read in the project checkout, as today. orq refuses when that file has uncommitted changes there, or is not in the commit the worktree starts from. A project checkout on another branch, whose committed copy differs from the base's, is not detected (Limits).
The file is `docs/items/item-017-worktree-per-item.md`, so the branch is `item/017-worktree-per-item`.

From the roadmap's idea "Walking skeleton" ("Worktree and branch per item"), spec-02 ("A lock per worktree"), ADR-007 ("A lock per worktree prevents two sessions on the same item"), ADR-009 ("Skipping permissions is allowed only inside an isolated worktree"), AGENTS.md ("After a merge, clean up what this change created: its worktree, ...; never remove what you did not create ... or anything with unmerged work: report those instead"), item 006 (the checkout steps), item 012 (the run lock and the journal), item 013 (resume) and item 015 (the CI record in a linked worktree). Items 001 to 016 are on main (98f3481). This item branches from there.

Today `orq run` creates the item's branch in the project checkout and switches to it. The person's checkout leaves `main`, every session runs there, and a resume expects the branch checked out there. This item adds a worktree mode. orq makes (or finds) a linked git worktree for the item, with the item's branch, and runs the whole item inside it: RED, GREEN, fix sessions, `shipcraft pr`, the facts and the signals. The person's checkout stays on its branch, with its files, untouched. After orq reads the merge, it removes the worktree it made, when nothing would be lost.

## Discovery card

- Problem:
  - `orq run` takes over the person's checkout for the whole item: it switches branches there, it refuses a dirty tree there, and a person cannot work on `main` while an item runs.
  - Two items cannot run at once from one project.
  - ADR-009 allows skipped permissions only inside an isolated worktree, and orq makes none.
- Success signal: in a temporary git repository with fake `shipcraft`, `claude`, `codex` and `gh`, `orq run <P> 901 --worktree` does this:
  - It prints `orq: worktree <P>.orq/item-901 created for item/901-readme-word from main`.
  - The fake claude runs with `pwd -P` equal to that worktree, and so do the fake `shipcraft` and `gh`.
  - The run reads the merge and prints `orq: worktree <P>.orq/item-901 removed; item/901-readme-word stays`, then exits 0.
  - All along, `<P>` stays on `main` with the same HEAD and the person's own uncommitted changes. The folder `<P>.orq` is gone at the end, and the branch holds the change.
- Out of this item:
  - making the worktree the default, and the usage line (choice 1);
  - a configurable worktree location, and a marker file that proves orq made a worktree (choice 2);
  - deleting the item's branch after the merge (choice 7);
  - updating the local `main` after a squash merge (Limits);
  - `git worktree prune` by orq (choice 9);
  - a worktree line in `--dry-run` (choice 12);
  - worktree-aware Next lines inside the inner run's refusals and the signal refusals (Limits);
  - a check for open locks on the base before the worktree is made (Limits);
  - a run of an item whose PR already merged (Limits);
  - skipped permissions (ADR-009), which waits for the autonomy levels. `CheckoutRun::isolated` carries the fact for that later item.
- Process:
  - This item is delivered by `orq run` without `--worktree` (the flag does not exist before the GREEN). The RED session writes the three new test files and the stubs. It may stop without committing: orq then runs `shipcraft red` and commits `test: RED for item 017` (item 006, steps 16 and 17). If the RED does commit, the commit must hold the tests, the stubs and the lock together.
  - No new crate and no new dependency. `Cargo.lock` and `architecture/blueprint.toml` do not change. The git commands stay in `orq-adapter-git` (ADR-004).
  - The first run with `--worktree` on this repository is the dogfood run after the merge (Limits).

## Measured for this item

Checked on 2026-12-06 on macOS (Darwin 27.2.0) with git 2.54.0 (Apple Git-157), shipcraft 2.97.0 and rustc 1.99.1. The work ran in throwaway repositories with no remote, made with `git init` and, for facts 3 and 17, `shipcraft init --lang other --command <cmd> --glob <glob>`, under the session's scratch folder, and deleted afterwards. Nothing ran in the real checkout. No real agent and no real `gh` ran. Fact 16 was read from the code at 98f3481. Fact 18 was run in a scratch build. Facts marked "(review)" were measured by a reviewer of this draft, in the same way.

1. `git worktree add -b item/001-a <path> refs/heads/main`, with `main` checked out in the project, worked for a sibling path (`<P>.orq/item-001`) and for a path under the git dir (`<P>/.git/orq/worktrees/002`). The project stayed on `main`, and `git status --porcelain` in the project printed nothing in both cases. Missing parent folders were created (`../deep/a/b/item-005`).
2. Git dirs in a linked worktree, with `--path-format=absolute`: `--show-toplevel` is the worktree, `--git-dir` is `<P>/.git/worktrees/<folder name>`, and `--git-common-dir` is `<P>/.git`, in both locations. A second worktree whose folder had the same name (`item-020`) got the git dir `<P>/.git/worktrees/item-0201`. So orq never derives a git dir from a path; it asks git.
3. Shipcraft in a linked worktree (core.hooksPath unset, the hooks of `shipcraft init`):
   - `git rev-parse --git-path hooks` printed `<P>/.git/hooks`, so the project's hooks run there.
   - `shipcraft status` printed the worktree's branch and its own open locks, and `shipcraft hooks installed`. At the same time, `shipcraft status` in the project on `main` printed `open locks: none`. Locks are files of the branch's tree, so they are per worktree.
   - In the sibling worktree `<P>.orq/item-030`, `shipcraft red` locked, the RED commit was checked (`RED commit checked: lock ... is committed open`), and the GREEN commit closed the lock (`lock .shipcraft/locks/7ebaff2daaf7.json closed in commit a57404b`). The same held under `<P>/.git/orq/worktrees/002`.
   - The hook's and the close's rows went to `<P>/.git/shipcraft/runs.jsonl` (the common dir), with the worktree's branch. `shipcraft ci --base main` wrote `ci.log`, `hook.log` and `red.log` under `<the worktree's git dir>/shipcraft/output` (item 015 fact 8 again).
4. `git worktree add --force <path> main`, with `main` checked out in the project, gave a second checkout of `main`. Then a commit on `main` in the project made that second checkout show `M  README.md` (staged, undoing the new commit). So a worktree on the base branch is unsafe, even for seconds.
5. `git worktree add -b <branch> <path> refs/heads/main` creates the branch before it checks the path. The branch was left behind, with no worktree record, in each of these cases:
   - an existing folder that holds a file: exit 128, `fatal: '<path>' already exists` (an existing empty folder worked);
   - a parent folder that cannot be written: exit 128, `could not create leading directories of '<path>/.git': Permission denied`;
   - a path that is a missing but registered worktree (fact 8): exit 128;
   - a SIGINT during the add: exit 128 (review).
   With a `post-checkout` hook that exits 3, the add exited 3 and left both the branch and the worktree record.
6. `git worktree add -b <branch> ...` when the branch exists: exit 255, `fatal: a branch named '<branch>' already exists`, and nothing was made.
7. `git worktree add <path> item/020-z` checked out the branch (`symbolic-ref HEAD` printed `refs/heads/item/020-z`). `git worktree add <path> refs/heads/item/021` made a detached HEAD.
8. A worktree folder deleted by hand:
   - `git worktree list --porcelain` still printed its record, with a line `prunable gitdir file points to non-existent location`;
   - `git worktree add <another path> <its branch>` gave exit 128, `fatal: '<branch>' is already used by worktree at '<missing path>'`;
   - `git worktree add <the same path> <its branch>` gave exit 128, `is a missing but already registered worktree; use 'add -f' to override, or 'prune' or 'remove' to clear`. With `-b <new branch>` it gave the same error and left the new branch (fact 5);
   - `git worktree remove <the missing path>` (no `--force`) exited 0, dropped only that record, and kept the branch. `git worktree prune` drops the records of every missing worktree.
9. `git worktree remove <path>` (no `--force`):
   - refused an untracked file and a modified file (exit 128, `contains modified or untracked files, use --force to delete it`), and kept the folder;
   - refused a locked worktree (exit 128, `cannot remove a locked working tree, lock reason: initializing`);
   - with only an ignored file (`target/big`, `.gitignore` holding `target/`): exit 0, the folder and its ignored files gone;
   - deleted `<P>/.git/worktrees/<name>` too, also while another process held the lock (`flock`) on `<that git dir>/orq/run.lock`;
   - left the parent folder: after the only worktree in `<P>.orq` was removed, `<P>.orq` existed and was empty.
10. After a squash merge of the item's branch into `main` (`git merge --squash`, then a commit), the branch's tip is not an ancestor of `main` (`merge-base --is-ancestor` exit 1). `git branch -d` then refused (`not fully merged`). While the worktree existed, `git branch -d` refused with `cannot delete branch '<b>' used by worktree at '<path>'`.
11. `git update-ref -d refs/heads/<b> <old>`: with a wrong `<old>`, exit 1 and the branch kept (`is at <x> but expected <old>`); with the right one, exit 0 and the branch gone.
12. `git switch main` inside a linked worktree: exit 128, `fatal: 'main' is already used by worktree at '<P>'`. So item 006's and item 013's Next lines that say `git switch <base> && git branch -D <branch>` fail when run in a worktree. For the same reason, `git switch <branch>` in the project fails while `<branch>` is in a worktree.
13. `File::try_lock` (the run lock's call, item 012), in one test program and a second process:
    - `<P>/.git/orq/run.lock` and `<P>/.git/worktrees/item-001/orq/run.lock` were both taken by one process. So the locks of two checkouts are independent.
    - A second handle on the same file, in the same process, got `WouldBlock`.
    - A second process got `WouldBlock` on both files while the first held them.
14. Upward lookups. In a folder `up` with `up/node_modules/leak`, `node -e "require.resolve('leak')"` found `up/node_modules/leak/index.js` from `up/.git/orq/worktrees/017`, and found nothing from the sibling `up.orq/item-017`. So a worktree nested in the project reads the project checkout's files when a tool searches the parent folders (node modules, linters, editor configs, Claude Code's CLAUDE.md files of parent folders). A sibling sees the same parents as the project.
15. `git worktree list --porcelain`:
    - run through a symbolic link to the project, it printed the real path. A path with a space came out as is. With `-z`, each line ends with NUL and an empty line ends each record.
    - The main worktree comes first, then the linked ones sorted by path, not in the order they were made (`det`, `gone`, `wt one` for worktrees made as `wt one`, `det`, `gone`).
    - A locked worktree has a line `locked <reason>` (`locked initializing`). After its folder was deleted, the record was not `prunable`, and `git worktree prune -v` kept it. `git worktree remove` refused it until `git worktree unlock`; then `git worktree remove` (folder missing) and `git worktree remove --force` (folder present with a changed file) each exited 0 and kept the branch.
    - A `kill -9` during `git worktree add -b` of a large tree left the record with the branch, `locked initializing`, a partial checkout and an `index.lock` (review).
16. The locked tests (read at 98f3481):
    - Every fake in `crates/orq-cli/tests` that runs during `orq run` exits 97 unless `pwd -P` (run_support's `script`) or `git rev-parse --show-toplevel` (each file's `git_guard`) is the project.
    - After a plain `orq run`, these assert `branch --show-current` is the item's branch in the project: `run_red.rs` line 141, `run_green.rs` 226, `run_mechanical.rs` 388 and 513, `run_pr.rs` 329, `run_pr_tmpdir.rs` 335, `run_interrupt.rs` 345, `run_journal.rs` 280, `run_resume.rs` 280, `run_fix.rs` 281.
    - These pin files in the project's git dir: `run_journal.rs` 732, 811 and 875 (`.git/orq/run.lock`), `run_resume.rs` 748 and 752 (`run.lock`, `session.json`), `run_fix.rs` 754 (`session.json`) and 1051 (`.git/shipcraft/output/ci.log`).
    - `run_red.rs` line 227 asserts the usage line exactly: `orq: usage: orq run <project> <item> [--dry-run] | orq --version`. `run_dry_run.rs` and `short_flags.rs` check only that stderr starts with `orq: usage:`, for `--bogus`, `-x`, `-h` and `-`.
    - run_support's `clean_command` removes only `GIT_*` variables from the environment. So a switch by environment variable would reach the locked tests from the shell that runs the suite.
    - Files that glob-import `orq_core` (`journal_files.rs`, `journal_fix.rs`, `shipcraft_fix.rs`, `protected_dot_slash.rs`, `fix_prompt.rs`, `fix_types.rs`) call no method on a `GitCli`, and `git_dirs.rs` imports only `VcsDirs`. So the new names clash with no locked file.
    - So any change of the default breaks at least 13 locked cases. A new flag breaks none.
17. A later RED may change a file that a closed lock lists: in a worktree whose lock `7e89c61e72e9` was closed, a changed `tests/need-src` plus a new failing test gave `RED locked at .shipcraft/locks/e84198e3214b.json`, and the RED commit was checked. This item does not use that (choice 1).
18. This file, saved as `docs/items/item-017-worktree-per-item.md` in a scratch folder and loaded through `ItemFiles::load("017")` (a scratch build against 98f3481's `orq-core` and `orq-adapter-item-files`), gave id `017`, lane `Behavior`, the path `docs/items/item-017-worktree-per-item.md`, and a frozen interface of 116 lines that starts with this file's Frozen interface section.
19. `git ls-tree -z --full-tree refs/heads/main -- <path>` printed the blob record for a committed file and nothing (exit 0) for a path not in that commit. A branch that does not exist gave exit 128 (`Not a valid object name`).
20. orq's journal (`orq-adapter-journal`) opens `journal.jsonl` with `append(true)`. Appends of two processes at once were not measured.

## Choices

1. Opt-in, by a flag. `orq run <project> <item> --worktree` runs in a worktree. Without the flag, every line, refusal and port call of `orq run` stays as today. Reasons:
   - The default cannot change without changing at least 13 locked binary cases (fact 16). A later item can do that in one RED, with the dogfood runs of this item as evidence.
   - An environment variable would leak into the locked tests (fact 16).
   - The flag is read like `--dry-run`: anywhere after `run`. `--worktree --dry-run` is the dry run, unchanged (choice 12).
   - The usage line stays as it is, because `run_red.rs` pins it (fact 16). spec-04 documents the flag. The item that makes the worktree the default rewrites the usage line with its tests.

   Rejected: changing the usage line now. It works (fact 17), but it edits a locked test for a flag that a later item retires.
2. The worktree's path is `W = <main>.orq/item-<id>`, where `<main>` is the path of the first record of `git worktree list` (git lists the main worktree first, fact 15), and `<id>` is the item's id. For this repository: `/Users/<user>/projects/shipcraft-orchestrator.orq/item-017`. Reasons:
   - A sibling sees the same parent folders as the project, so no tool reads the project checkout's files by searching upward (fact 14). A path under the project or under its `.git` does.
   - Git, Shipcraft's hooks and the lock close work there (facts 1 to 3).
   - The path is the same whatever checkout of the repository runs orq. So "this path is `W`" is the fact that orq made the worktree (choice 7), also for a later run in a later process.
   - Paths under `.git` may be treated as special by agent sandboxes. That was not measured (no real agent may run here). The sibling avoids the question.
   - The name `item-<id>` is short. The folder `<main>.orq` holds every item's worktree of that repository.

   Rejected: `<common dir>/orq/worktrees/<id>` (fact 14, and the doubt about sandboxes); a folder inside the project (fact 14, and it shows as untracked in the person's `git status`); a setting (no second location is needed yet); a marker file in `W`'s git dir that proves orq made it. A marker needs a new port method and a case. A person who makes a worktree by hand at exactly `W`, with the item's branch, loses nothing to the removal after the merge: the PR merged, and git refuses untracked and modified files (fact 9). Only ignored files go (Status, choice 7).
3. A fresh item: `git worktree add -b <branch> W refs/heads/<base>`. The branch and the worktree are made by one git command, from the base branch's tip. Reasons:
   - The person's checkout is never switched.
   - A worktree on the base branch itself (`--force`) is unsafe (fact 4).
   - A detached worktree would need item 006's checkout to accept a detached HEAD, and that changes the inner run.
   - With the branch checked out, the existing `run_with_fixes` runs in `W` unchanged. Item 013's checkout sees the item's branch checked out and resumes. Its decision reads the facts: no commit and no lock gives `red` (behavior lane) or `green` (mechanical lane).
   - So the run prints `orq: resuming item <id> at red on <branch>` (or `at green`), not `orq: branch <branch> created from <base>`. The worktree line before it says what was made.
   - Item 013's resume path skips item 006's checks on the base (the item file committed, no open lock). Choice 13 puts the item file's check back before the add. The open-lock check stays a Limit.

   The adapter refuses an existing path before git runs, because git creates the branch even when it then refuses the path (fact 5). A failed add can still leave the branch, or the branch and the record (fact 5: a signal, a parent folder git cannot write, a failing `post-checkout` hook). orq removes neither. The next run finds them (choice 4, rows 5 and 8).
4. How orq finds the item's checkout: by `git worktree list --porcelain -z` records, never by words. Let `B` be the item's branch (item 006's name, from the item file found in the project). The rows, in this order:
   1. No record at all: refused (git listed no worktree).
   2. A record with branch `B` that is locked: refused. git keeps a locked record, also when its folder is gone, and refuses to remove it (fact 15). The reason `initializing` means an add was cut short.
   3. A record with branch `B` that is `prunable`: refused (choice 9).
   4. A record at `W` whose branch is not `B` (another branch, or a detached HEAD): refused. git would refuse `W` for `B` and leave a branch behind (facts 5 and 8). The work in it may be someone's.
   5. A record with branch `B` at `W`: orq prints `orq: worktree <W> reused for <B>` and runs the item there. This row comes before row 6, so a person who runs `orq run <W> <item> --worktree` from inside `W` reuses it.
   6. A record with branch `B` whose path is the project's top folder (`root()`): the old layout. orq prints `orq: <B> is checked out in <root>; orq run goes on there, without a worktree` and runs the item there, as today, with the project path as given. It removes nothing afterwards. Reason: items started before this item keep resuming, and the person chose that checkout.
   7. A record with branch `B` anywhere else: refused. orq runs an item only in the project checkout given or in its own worktree, never in a third checkout someone else uses.
   8. No record has `B`, and `B` exists: `git worktree add W B`, then `orq: worktree <W> created for <B>`. For example after an old-layout branch was left with `main` checked out, or after a failed add left the branch (fact 5).
   9. No record has `B`, and `B` does not exist: choice 3, then `orq: worktree <W> created for <B> from <base>`.
5. The run lock stays one per checkout (item 012). No second lock on the project. Reasons:
   - Locks in different git dirs are independent (fact 13), so two items can run at once, each in its own `orq` process and worktree (not tested here). One process runs one item: orq-cli's signal state and its run lock handle are per process.
   - Two runs of the same item meet in `W`'s lock: the second run finds `W` by its branch (choice 4, row 5), and its inner run is refused by `W`'s lock (item 012). orq then reads that lock itself and keeps `W` (Behavior, step 8). Two fresh runs racing on the add meet in git: the loser finds `W` already there (the adapter's check) or the branch already made (fact 6), and makes nothing.
   - The one danger is a removal under another run. So orq takes `W`'s run lock before it reads the record and removes `W` (choices 6 and 7), through a `RunLock` port of its own. The inner run's lock is always released before that (`locked`, item 012; fact 13: a second handle in the same process would block).
6. After a refusal of the inner run, orq removes `W` only when this run made `W` and nothing was committed in it:
   - it takes `W`'s run lock (the git dir from git, fact 2);
   - it reads the list again: `W`'s record must have branch `B` at the commit `C` that `W` had right after the add (read from the list after the add);
   - `git worktree remove W` without `--force` must succeed (git refuses untracked and modified files, fact 9);
   - then it releases the lock, and, only when this run made `B` (choice 3), deletes `B` with `git update-ref -d refs/heads/<B> <C>` (fact 11), so a branch that moved is never deleted.

   Otherwise `W` stays, and orq prints the line that says how to work in it (choice 10), or that another run holds it. Reasons:
   - A refusal before any work (an open lock on the base, a missing role or brief) would otherwise leave a worktree and a branch made from a base that the person must fix first. The next run would resume that stale branch and refuse again.
   - A refusal after work (a commit, a dirty tree) keeps everything, as today.
   - A worktree this run did not make is never removed after a refusal.
   - The inner run's checks (`.shipcraft.toml`, the roles, the frozen interface) run in `W`, on the base's commit, which is what the sessions will use. Running them first in the project checkout would read the person's branch and working tree instead, and run `shipcraft status` there. So orq keeps the inner run as the authority, and this removal undoes what the run made.
7. After the merge: the inner run returned the item's run, so the PR was read as merged at the head CI and review judged (`ItemRun::head()`, item 009). That is the fact that the work is merged; the branch's tip is not an ancestor of `main` after a squash merge (fact 10). orq removes `W` when all of these hold:
   - the item ran in `W` (choice 4, rows 5, 8 or 9);
   - `W`'s run lock is free;
   - the list's record of `W` has branch `B` at `ItemRun::head()`, so nothing was committed after the merged head;
   - `git worktree remove W` (no `--force`) succeeds, so no untracked or modified file is lost. Ignored files (build output, an ignored `.env`) go with the folder (fact 9), and so does `W`'s git dir (choice 8).

   Then it prints `orq: worktree <W> removed; <B> stays`. Otherwise `W` stays, with a line that gives the reason. The run still ends with exit 0: the item is merged.

   The branch stays. Reasons: AGENTS.md lists the worktree, not the branch; after a squash, deleting it needs `git branch -D` (fact 10); the branch holds the unsquashed history.

   The folder `<main>.orq` goes when it is empty after a removal (AGENTS.md: "temp folders"; fact 9). The adapter's `remove` does it with `fs::remove_dir`, which never removes a folder that holds anything; git makes the folder again on the next add (fact 1).
8. Every phase runs inside the checkout choice 4 picks. orq-cli builds today's ports (`ShipcraftCli`, `ItemFiles`, `GitCli`, `GhCli`, and the shared `AgentCli` and `JournalFiles`) on that path and calls `run_with_fixes` there, through a new port `ItemCheckout`. So, with no change to the inner run:
   - each session's `dir` is `W` (item 006's `root()`, which accepts a linked worktree's top folder, fact 2), and its session file is `<W's git dir>/orq/session.json` (item 013);
   - the run lock is `<W's git dir>/orq/run.lock`, and the journal stays `<common dir>/orq/journal.jsonl` (item 012);
   - `shipcraft red`, the hooks, the locks, `runs.jsonl` and `ci.log` work as in fact 3 and item 015 fact 8;
   - `shipcraft pr` and `gh` run in `W` like every other child. A real `shipcraft pr` from a worktree was not run here (it needs a remote). The live check replaces it with a wrapper, so the dogfood run is the first real one;
   - the signal watcher keeps its refusals; with `--worktree` it writes the kept line of "The command line" before them, because those refusals' Next lines were written for the checkout on the item's branch and, run in the project, stash the person's work and can move `main` (`git reset --keep`; measured in a throwaway repo: local `main` dropped the person's commit and took the unmerged item commit).

   Everything under `W`'s git dir (Shipcraft's `shipcraft/output/*.log`, orq's `orq/session.json` and `orq/run.lock`, `W`'s HEAD reflog) is deleted with the worktree (fact 9). Records an item keeps after its merge belong under the common dir (`<common dir>/orq/`, beside `journal.jsonl`). A later item that needs the CI log after the merge (the roadmap's context pack, the numbers per item) copies it there before the removal.
9. A `prunable` record of `B` is refused with a Next line that names `git worktree remove <its path>`, which drops only that record and keeps the branch (fact 8). orq does not prune and does not remove the record itself: `git worktree prune` drops the records of every missing worktree, also ones orq did not make (a worktree on a drive that is not mounted).
10. When the inner run refuses and `W` stays, orq prints, before the refusal, the kept line `K`: `orq: worktree <W> kept for <B>; run the Next line's commands in <W> (git switch <base> fails there), then go on with orq run <project> <id> --worktree; to start over, once no orq run or session uses it: git worktree remove <W> && git branch -D <B> (this drops every commit on <B>)`. Reasons:
    - The inner refusals' Next lines were written for the project checkout. `git switch <base>` fails in a worktree (fact 12), and a plain `orq run` in the project then refuses with a Next line that fails too (Limits). Rewriting them is a later item.
    - The start-over advice carries its guard and its loss, like item 006's and item 013's texts. When another orq run holds `W`'s lock, orq prints `orq: worktree <W> kept: another orq run holds it (<lock path>)` instead, with no start-over advice (choice 5).
11. Ports, additive only (ADR-003, ADR-004): a new port `Worktrees` (list, add, remove, the git dir of a worktree, delete a branch at a commit, whether a branch holds a file), implemented by `GitCli`; a new port `ItemCheckout` with its argument `CheckoutRun`; a new type `WorktreeEntry`; a new constructor `ItemRun::new`; a new entry point `run_in_worktree` with `WorktreePorts`. `run_with_fixes` and every older entry point, port and type keep their calls and texts. The core parses no git text: the adapter turns the porcelain records into `WorktreeEntry` values. `CheckoutRun` carries the base, so orq-cli never reads its `BASE` a second time, and `isolated` (true only in orq's own `W`) for ADR-009's later item. The git dir method is named `worktree_git_dir`, so it never clashes with `VcsDirs::git_dir` on `GitCli` (error E0034 in a file that imports both traits).
12. `--dry-run` (with or without `--worktree`) prints exactly today's plan and runs no git. Reason: item 003's dry run reads only Shipcraft and the item file and makes nothing, and the worktree mode's first step makes a folder and a branch.
13. The item file is checked before the add (rows 8 and 9), with the commit `W` will start from, `R` (`<base>` for row 9, `B` for row 8):
    - `vcs.changed_paths()` in the project: when it lists the item file's path, orq refuses. The sessions would read the committed copy, not the person's edits.
    - `trees.holds(R, <path>)`: when `R`'s commit does not hold the file, orq refuses. The inner run would otherwise say `item <id> not found / no file in docs/items matches it` about a file the person can see.

    Reasons: item 006 checks both through the clean tree and `is_committed`, and the resume path that runs in `W` skips them (choice 3). The person's other changes (`README.md`, untracked files) do not matter. Rejected: reading the item from the base's tree (a new `ItemSource` over `git show`), which a later item may add.

## Behavior

### `run_in_worktree` (`orq-core`)

`run_in_worktree(project, item, base, ports, progress)`. Every port call below goes through `WorktreePorts`. Every refusal is three lines, by `orq`. Port errors before the add use item 006's texts before the branch (`Stage::BeforeBranch`): `orq refused: <what> failed`, `Why: <detail>`, `Next: fix what <what> reported, then run again`, and its texts for `Missing` and `Refused`. Every path, branch, lock path and git reason that orq writes in a line or a refusal goes through the control-character filter of item 013's `clean` (every control character but tab dropped). `<project>` is the argument as given; `<id>` is the item's id (`ItemSpec::id`).

1. `items.load(item)`. An `ItemError` is refused with `dry_run`'s texts (item 003). The item file's path and the branch name `B = item/<id>-<slug>` follow item 006's step 3, with its three refusals (no path, outside the project, not named `item-<id>-<slug>.md`).
2. `vcs.root()`: the project's top folder.
3. `trees.list()`. With no record, refuse `orq refused: git worktree list failed` / `Why: git listed no worktree` / `Next: fix what git worktree list reported, then run again`. The first record is the main worktree, and `W` is its path's parent folder joined with `<its file name>.orq/item-<id>`.
4. Choice 4's rows 2 to 9, in order:
   - a record with branch `B` that is locked: refuse
     - `orq refused: the worktree of <B> is locked (<reason>): <its path>` (`<reason>` is git's, or `no reason given`)
     - `Why: git refuses to remove or reuse a locked worktree, and the reason initializing means a git worktree add was cut short`
     - `Next: if the reason is initializing, run git worktree unlock <its path> && git worktree remove --force <its path> (<B> and its commits stay), then run orq run <project> <id> --worktree again; otherwise ask whoever locked it`
   - a `prunable` record with branch `B`: refuse
     - `orq refused: the worktree of <B> is gone: <its path>`
     - `Why: its folder was deleted, and git still lists it, so git refuses to check <B> out anywhere else`
     - `Next: run git worktree remove <its path> (the folder is already gone; it drops only this record, and <B> and its commits stay), then run orq run <project> <id> --worktree again`
   - a record at `W` whose branch is not `B`: refuse
     - `orq refused: <W> is a worktree of <its branch, or a detached HEAD>, not of <B>`
     - `Why: orq makes item <id>'s worktree at <W>, and git keeps that folder for another checkout`
     - `Next: keep or move any work in <W> (git -C <W> status, git -C <W> log), then run git worktree remove <W> and orq run <project> <id> --worktree again`
   - a record with branch `B` at `W`: progress `orq: worktree <W> reused for <B>`, then step 6.
   - a record with branch `B` at `root`: progress `orq: <B> is checked out in <root>; orq run goes on there, without a worktree`, then `checkout.run(<CheckoutRun: dir project, item as given, base, isolated false>)`, and its result is returned unchanged (review round 1: the item argument as given, as today). Nothing else is called.
   - a record with branch `B` at another path `X`: refuse
     - `orq refused: <B> is checked out in <X>`
     - `Why: orq run --worktree runs an item in the project checkout given or in its own worktree <W>, never in another checkout`
     - `Next: run orq run <X> <id> --worktree to go on there, or switch <X> to another branch, then run orq run <project> <id> --worktree again`
   - no record with branch `B`: `vcs.branch_exists(B)`, then step 5.
5. The add. `R` is `B` when `B` exists, `base` when it does not.
   - `vcs.changed_paths()`. When it lists the item file's path: refuse `orq refused: item file <path> has changes in <root>` / `Why: orq makes the item's worktree from <R>'s commit, so the sessions would read the committed item file, not these changes` / `Next: commit <path> on <R>, then run orq run <project> <id> --worktree again`.
   - `trees.holds(R, <path>)`. `Ok(false)`: refuse `orq refused: item file <path> is not committed on <R>` / `Why: orq makes the item's worktree from <R>, and the sessions read the item file there` / `Next: commit <path> on <R>, then run orq run <project> <id> --worktree again`.
   - `trees.add(W, B, from)`, where `from` is `None` when `B` exists and `Some(base)` when it does not. A `Failed` error is refused as `orq refused: git worktree add failed` / `Why: <detail>` / `Next: fix what git worktree add reported (move or delete <W> if nothing in it is yours), then run orq run <project> <id> --worktree again`; `Missing` and `Refused` as item 006's.
   - Progress `orq: worktree <W> created for <B>` (`None`) or `orq: worktree <W> created for <B> from <base>` (`Some`).
   - `trees.list()` again. The record of `W` with branch `B` gives the commit `C` it starts at. When that list fails, or has no such record, or the record has no head, `C` is unknown: the run goes on, and step 8 keeps `W`.
6. `checkout.run(<CheckoutRun: dir W, item, base, isolated true>)`, with `progress` passed through. The item is not the argument as given (an absolute path to the item file names the project checkout, not `W`). It is (review round 2, which replaces round 1's rule):
   - the item's id when the argument is an id (item 003: neither contains `/` nor ends in `.md`);
   - otherwise the loaded spec's `path()` (relative to the project, so the same file in `W`), whatever folder it is in: what the person typed names one file, and an id could name another (a file in a subfolder of `docs/items`, or a second file with the same id);
   - the id when the argument is a path and `path()` is `None`.
7. `Ok(run)`: the removal of choice 7.
   - `trees.worktree_git_dir(W)`, `wall.now()`, then `lock.acquire(<that git dir>, <id>, <now>)`.
     - `Ok(Some(holder))`: progress `orq: worktree <W> kept: another orq run holds it (<holder.path()>)`, and stop.
   - `trees.list()`. Unless the record of `W` has branch `B` and head `run.head()`: `lock.release()`, progress `orq: worktree <W> kept: it is not on <B> at the merged head <run.head()>`, and stop.
   - `trees.remove(W)`, then `lock.release()`. `Ok`: progress `orq: worktree <W> removed; <B> stays`.
   - A port error at `worktree_git_dir`, `acquire`, `list` or `remove`: progress `orq: worktree <W> kept: <reason>`, where `<reason>` is `<what> failed: <detail>` for `Failed`, `<program> is not installed or not on PATH` for `Missing`, and the refusal's what (`Refusal::what`) for `Refused`.
   - `release` is called exactly once when `acquire` returned `Ok(None)`, after the last `list` or `remove`, and never otherwise.
   - The result is `Ok(run)` in every case.
8. `Err(refusal)` from step 6:
   - `trees.worktree_git_dir(W)`, `wall.now()`, `lock.acquire(..)`.
     - `Ok(Some(holder))`: progress `orq: worktree <W> kept: another orq run holds it (<holder.path()>)`. No `K`. Nothing is removed.
     - A port error at `worktree_git_dir` or `acquire`: progress `K`.
   - With `Ok(None)`, when this run added `W` (step 5) and `C` is known: `trees.list()`. When the record of `W` has branch `B` at `C`: `trees.remove(W)`, then `lock.release()`. When the remove succeeded:
     - and step 5 had `Some(base)`: `trees.delete_branch(B, C)`. `Ok`: progress `orq: worktree <W> removed and <B> deleted: the run left no commit there; follow the refusal's Next on <base>, not on <B>, then run orq run <project> <id> --worktree`. An error: progress `orq: worktree <W> removed; <B> kept: <reason>` (step 7's reason).
     - and step 5 had `None`: progress `orq: worktree <W> removed: the run left no commit there; <B> stays`.
   - In every other case with `Ok(None)` (`W` reused, `C` unknown, `W` not at `B` and `C`, a `list` error, the remove refused): `lock.release()` (once, after the last `list` or `remove`), then progress `K`.
   - The result is the inner refusal, unchanged.

A refusal in steps 1 to 4 makes nothing. A refusal in step 5 before `add` makes nothing; a failed `add` may leave `B`, or `B` and `W` (fact 5), and orq removes neither.

### `GitCli` as `Worktrees` (`orq-adapter-git`)

Every child runs as today: in the project (or, for `worktree_git_dir`, in the given worktree), standard input `/dev/null`, `GIT_*` removed, `GIT_CEILING_DIRECTORIES` the canonical parent of that folder.
- `list()`: `git worktree list --porcelain -z`. One `WorktreeEntry` per record, in git's order. `worktree <path>` gives the path. `HEAD <id>` gives the head (`Sha::parse`). `branch refs/heads/<name>` gives the branch `<name>`. A `prunable` line (with or without a reason) sets prunable. A `locked` line sets locked, with the text after `locked ` as the reason (empty when there is none). `bare` and `detached` lines are skipped. A non-zero exit is `Failed { what: "git worktree list", detail: <exit and last stderr line, as today's `ended`> }`. A record with no `worktree` line, or a path that is not UTF-8, is `Failed` with `what` `git worktree list`.
- `add(path, branch, from)`: when anything exists at `path` (`symlink_metadata` succeeds), `Failed { what: "git worktree add", detail: "<path> already exists" }`, and git does not run (fact 5). Else `git worktree add -b <branch> <path> refs/heads/<from>` for `Some(from)`, or `git worktree add <path> <branch>` for `None` (fact 7). A non-zero exit is `Failed` with `what` `git worktree add`.
- `remove(path)`: `git worktree remove <path>`, never `--force`. A non-zero exit is `Failed` with `what` `git worktree remove`. After a success, `fs::remove_dir(<path's parent>)`; it removes that folder only when it is empty, and its error is ignored.
- `worktree_git_dir(path)`: `git rev-parse --path-format=absolute --git-dir`, run in `path`; as `VcsDirs::git_dir` on a `GitCli` of that path.
- `delete_branch(branch, at)`: `git update-ref -d refs/heads/<branch> <at>`. A non-zero exit is `Failed` with `what` `git update-ref`.
- `holds(branch, path)`: `Ok(false)` for an empty path, an absolute path or one with a `..` part, without running git. Else `git --literal-pathspecs ls-tree -z --full-tree refs/heads/<branch> -- <path>` (fact 19): `Ok(true)` when it prints one blob record for exactly `<path>`, `Ok(false)` otherwise (nothing, or a tree record for a folder). A non-zero exit is `Failed` with `what` `git ls-tree`. (The parse of `is_committed`, on another ref.)

### The command line

- `orq run <project> <item> --worktree`, in any order after `run`, like `--dry-run`. With `--dry-run`, it is today's dry run.
- Without `--dry-run`: orq-cli builds `WorktreePorts::new(&items, &git, &git, &lock, &SystemClock, &checkout)` on the project, where `lock` is a `JournalFiles::new()` of its own (not the shared one), and calls `run_in_worktree(project, item, BASE, …)`. Its `ItemCheckout` builds item 015's ports on `run.dir()`, with the shared `AgentCli` and `JournalFiles`, and calls `run_with_fixes(run.dir(), run.item(), run.base(), SESSION_TIMEOUT, POLL, …)`. It ignores `run.isolated()` in this item. The progress lines go to stdout and to `follow`, as today.
- With `--worktree`, `follow` also keeps `W` and `B` from the progress lines `orq: worktree <W> created for <B>` (with or without ` from <base>`) and `orq: worktree <W> reused for <B>`. It forgets them at a line that starts `orq: worktree <W> removed`. When a signal comes while `W` is kept, the watcher writes to stdout, before its refusal on stderr, the line `orq: worktree <W> kept for <B>; run the Next line's commands in <W>, not in <project> (there, git stash and git reset act on your own work), then go on with orq run <project> <item> --worktree`. `<project>` and `<item>` are the arguments as given. Paths go through the control-character filter. Without `--worktree`, the watcher is unchanged.
- Without `--worktree`, nothing changes. The usage line does not change.
- spec-04's Behavior gains: "`orq run <project> <item> --worktree` runs the item in its own git worktree, `<main checkout>.orq/item-<id>`, and removes it after the merge (item 017)." The GREEN writes that line.

### Limits and open points for later items (not tested here)

- The worktree is not the default (choice 1). Locked binary cases of items 006 to 016 assume the old layout (fact 16).
- A fresh item prints item 013's resume line (choice 3).
- Inner refusals keep their Next lines, written for the project checkout. Choice 10's line is printed before them. The refusals a signal writes (items 008, 009 and 015) keep their texts and do not name `W`; with `--worktree` the watcher writes the kept line before them ("The command line", criterion 27). A signal between the worktree line and the inner run's resume line gives item 008's refusal before the branch. A signal during the removal after the merge gives item 009's interrupted PR refusal and exit 128+n, although the PR merged. In both cases the next `orq run … --worktree` reuses `W` (row 5) and goes on.
- A plain `orq run` (without `--worktree`) on a project on `main` while `B` lives in `W` gets item 013's `branch <B> already exists, and main is checked out` with `Next: git switch <B> …`, which fails while `W` exists (fact 12). The item that makes the worktree the default fixes it.
- An open lock on the base is not checked before the add. The inner run refuses it with item 013's texts, which name `B`. orq then deletes `B` (choice 6), and its line says to follow the Next on the base.
- The item file is read in the project checkout (choice 13). A project checkout on another branch whose committed copy of the item file differs from the base's is not detected: the sessions read the base's copy. An item file that exists only on the base, not in the project checkout, is refused as not found.
- Running `orq run --worktree` on an item whose PR already merged is not tested: `B` exists with no record (row 8), so orq makes `W` again, and item 013 resumes at `pr` on a squash-merged branch. Whether `shipcraft pr` then pushes or opens a second PR was not measured. A later item reads the merged PR first; until then, a merged item is not run again.
- The local `main` is not updated after a squash merge, and orq never moves it: the person's checkout is theirs. The next item's worktree starts from the local `main`. `git pull` on `main` before the next run is the person's step, as today.
- `gh pr merge --delete-branch` (or `shipcraft merge`) cannot delete the local branch while `W` exists (fact 10). orq keeps it too (choice 7). Merged item branches pile up until a person deletes them with `git branch -D`. The live check records `shipcraft merge`'s exit code while `W` exists.
- Each worktree builds its own `target/` (ignored; it goes with the worktree, fact 9). Disk use grows with the items running at once.
- A worktree holds only tracked files. Untracked config, installed dependencies and a warm `target/` of the project checkout are not there. So each item starts with a cold build, inside the 60-minute session timeout and Shipcraft's `ci_timeout = 1800`.
- The removal deletes `W`'s ignored files (an ignored `.env` or `.claude/settings.local.json` a session wrote) and `W`'s git dir (`ci.log`, `session.json`, the HEAD reflog). An editor or shell open in `W` holds no orq lock, and a clean `W` is removed under it.
- A locked worktree (`git worktree lock`) is refused before the run (row 2); one locked during the run is never removed: `remove` fails and the line names git's reason.
- Between `symlink_metadata` and `git worktree add`, a second run can make the folder; that add then fails and may leave `B` (fact 5). It needs two runs racing on the same new item.
- Two items at once, each in its own `orq` process, are not tested here. The journal's appends from two processes were not measured (fact 20).
- Paths in Next lines are not quoted. A path with a space, like the tests' `project with spaces.orq`, must be quoted by hand when copied.
- `git worktree list --porcelain -z` needs git 2.36 or later, and the `prunable` line git 2.31. An older git fails `list` with its own message (`git worktree list failed`).
- A project whose main worktree is a bare repository gets `W` beside that repository (`<repo>.git.orq/item-<id>`). Not tested.
- The Codex RED sandbox (`-s workspace-write`) in a linked worktree was not measured. The worktree's git dir is outside the worktree, so a sandboxed `git commit` there likely fails. orq already runs `shipcraft red` and the RED commit itself when the RED session stops without committing (item 006). The dogfood run checks it.
- Claude Code's reading of CLAUDE.md files in parent folders was not measured; fact 14 measured node's lookup only.
- The live check, by hand, after the GREEN, recorded in this item's PR:
  - A throwaway clone with no remote, Shipcraft's hooks installed, and a mechanical item.
  - A `shipcraft` wrapper first on `PATH` passes every command to the real Shipcraft except `pr`. For `pr`, it runs the real `shipcraft ci --base main` and writes the files a fake `gh` serves (the PR at HEAD, `shipcraft/ci` from the real exit, an approving review), as item 015's live check did. A marker file turns the PR to merged.
  - The real claude is the green role.
  - The PR records: the worktree line; `git worktree list` during the session; the person's checkout on `main` with the same HEAD and the same `git status` before, during and after; claude's working folder (the worktree); the `runs.jsonl` row in the common dir and `ci.log` under the worktree's git dir; the journal rows; `orq: worktree <W> removed; <B> stays`; the folder and `<P>.orq` gone and the branch kept.
- The first dogfood run, after the merge: the next item of this repository runs with `orq run <this checkout> <item> --worktree` from the main checkout on `main`. The PR of that item records the Codex RED in the worktree (the sandbox point above), the GREEN, `shipcraft pr` from the worktree, the exit code of `shipcraft merge` while the worktree exists, and the removal.

## Frozen interface

```rust
// orq-core: new items only.

/// One record of `git worktree list --porcelain`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeEntry { /* private */ }
impl WorktreeEntry {
    /// No head, no branch, not prunable, not locked.
    pub fn new(path: &Path) -> WorktreeEntry;
    pub fn with_head(self, head: Sha) -> WorktreeEntry;
    /// The branch's short name, without `refs/heads/`.
    pub fn with_branch(self, branch: &str) -> WorktreeEntry;
    pub fn with_prunable(self) -> WorktreeEntry;
    /// Git's lock reason; empty when the `locked` line has none.
    pub fn with_locked(self, reason: &str) -> WorktreeEntry;
    pub fn path(&self) -> &Path;
    pub fn head(&self) -> Option<Sha>;
    pub fn branch(&self) -> Option<&str>;
    pub fn prunable(&self) -> bool;
    pub fn locked(&self) -> Option<&str>;
}

/// Port: the repository's worktrees. Never gains a required method.
pub trait Worktrees {
    /// Every record, in git's order; the first is the main worktree.
    fn list(&self) -> Result<Vec<WorktreeEntry>, ToolError>;
    /// A new worktree at `path` with `branch`: a new branch from the tip of the branch `from`,
    /// or, with `None`, the existing `branch`. Nothing may exist at `path`.
    fn add(&self, path: &Path, branch: &str, from: Option<&str>) -> Result<(), ToolError>;
    /// Removes a worktree with no untracked or modified file, never forcing; then its parent
    /// folder, only when that folder is empty.
    fn remove(&self, path: &Path) -> Result<(), ToolError>;
    /// The worktree's own git dir, absolute.
    fn worktree_git_dir(&self, path: &Path) -> Result<PathBuf, ToolError>;
    /// Deletes `refs/heads/<branch>` only while it points at `at`.
    fn delete_branch(&self, branch: &str, at: &Sha) -> Result<(), ToolError>;
    /// Whether the tip of the branch `branch` holds the file `path` (relative to the top folder).
    fn holds(&self, branch: &str, path: &str) -> Result<bool, ToolError>;
}

/// What `ItemCheckout::run` runs: built by `run_in_worktree` only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckoutRun { /* private */ }
impl CheckoutRun {
    /// The checkout: `W`, or the project as given (choice 4, row 6).
    pub fn dir(&self) -> &str;
    /// What the inner run loads: in `W`, the item's id when the argument is an id, else the item
    /// file's path relative to the project; in the project (row 6), the argument as given.
    pub fn item(&self) -> &str;
    /// `run_in_worktree`'s `base`.
    pub fn base(&self) -> &str;
    /// True only for orq's own worktree `W`.
    pub fn isolated(&self) -> bool;
}

/// Port: runs the item in one checkout and returns what `run_with_fixes` returns there.
pub trait ItemCheckout {
    fn run(&self, run: &CheckoutRun, progress: &mut dyn FnMut(&str)) -> Result<ItemRun, Refusal>;
}

pub struct WorktreePorts<'a> { /* private */ }
impl<'a> WorktreePorts<'a> {
    pub fn new(
        items: &'a dyn ItemSource,
        vcs: &'a dyn VcsRead,
        trees: &'a dyn Worktrees,
        lock: &'a dyn RunLock,
        wall: &'a dyn WallClock,
        checkout: &'a dyn ItemCheckout,
    ) -> WorktreePorts<'a>;
}

impl ItemRun {
    pub fn new(
        item: ItemSpec,
        branch: &str,
        lock: Option<&str>,
        number: u64,
        url: &str,
        head: Sha,
        merge_commit: Sha,
    ) -> ItemRun;
}

/// `orq run --worktree` without `--dry-run`, in the order under Behavior.
pub fn run_in_worktree(
    project: &str,
    item: &str,
    base: &str,
    ports: &WorktreePorts<'_>,
    progress: &mut dyn FnMut(&str),
) -> Result<ItemRun, Refusal>;

// orq-adapter-git
impl orq_core::Worktrees for GitCli { /* Behavior */ }

// orq-cli: `orq run <project> <item> [--dry-run] [--worktree]`; the usage line is unchanged.
```

The lines and refusals are exactly those under Behavior. Every other public item keeps its signature.

The RED's stubs:
- `WorktreeEntry`, `CheckoutRun`, `ItemRun::new` and `WorktreePorts::new` hold what they are given (plain data, written in full by the RED); `CheckoutRun` has its private fields and accessors, and the GREEN adds the private constructor `run_in_worktree` uses;
- `run_in_worktree` returns `Err(Refusal::new("orq", "stub", "stub", "stub"))`;
- each `Worktrees` method of `GitCli` returns `Err(ToolError::Failed { what: "stub".into(), detail: "stub".into() })`;
- `orq-cli` keeps `--worktree` a usage error until the GREEN.

Test files, all new. No locked file changes:
- `crates/orq-core/tests/run_in_worktree.rs` (criteria 1 to 14), with its own in-memory fakes (below).
- `crates/orq-adapter-git/tests/git_worktrees.rs` (criteria 15 to 20), using the locked `fixtures/run_support.rs` as `git_dirs.rs` does, with `GitCli::new(<P>).with_environment(&[("PATH", …), ("HOME", …), ("XDG_CONFIG_HOME", …)])` (item 006's rule for git adapter cases).
- `crates/orq-cli/tests/run_worktree.rs` (criteria 21 to 27), using the locked `fixtures/run_support.rs`.

Test safety (items 006 to 016's rules):
- Every folder is under the case's folder in `CARGO_TARGET_TMPDIR` (run_support's `Case`). `W` is `<case root>/project with spaces.orq/item-901`, strictly inside the case's folder. Every setup git command goes through `c.git_at`, which removes `GIT_*` and sets `GIT_CEILING_DIRECTORIES`, `HOME` and `XDG_CONFIG_HOME`. Setup in `W` uses `c.git_at(&W, …)`.
- `core.hooksPath` is the case's `hooks` folder (run_support's `init_at`). The config is shared, so `W` uses it too.
- orq runs with `PATH` = the case's `bin` and `tools` (git only), `TMPDIR` the case's `tmp`, and the `GH_*`/`GITHUB_*` variables removed, as `run_resume.rs`'s `mechanical::command` does. No real `gh`, codex, claude or Shipcraft runs.
- Fakes that must run in the worktree check `pwd -P` and `git rev-parse --show-toplevel` against `W`. run_support's `script` checks the project, so the new file writes those scripts itself (the same body, with `W` in the guards). The `shipcraft pr` fake's body-path check names `W` where `run_resume.rs` names the project. In criteria 24 (the old layout) and 26 (the dry run, which runs `shipcraft status` in the project) the guards name the project.

## Acceptance criteria (countable)

### In `orq-core` (`crates/orq-core/tests/run_in_worktree.rs`)

Fakes, each pushing to one shared log:
- `ItemSource`: `load(item)` logs `load:<item>` and returns `SPEC` = `ItemSpec::new("002", "Rounds and SHA", Lane::Behavior, Some("interface")).with_path("docs/items/item-002-rounds-and-sha.md")`, or a queued result.
- `VcsRead`: `root()` logs `root` and returns `/work/project` (or a queued result); `branch_exists(b)` logs `branch_exists:<b>` and returns a queued result (default `Ok(false)`); `changed_paths()` logs `changed` and returns a queued result (default `Ok(vec![])`). Other methods panic.
- `Worktrees`: `list` logs `list` and returns the next queued result (an empty queue panics); `add` logs `add:<path>:<branch>:<from or ->`; `remove` logs `remove:<path>`; `worktree_git_dir` logs `git_dir:<path>` and returns `G`; `delete_branch` logs `delete_branch:<branch>:<at>`; `holds` logs `holds:<branch>:<path>`. Each returns from its own queue; `add`, `remove` and `delete_branch` default to `Ok(())`, `worktree_git_dir` to `Ok(G)`, `holds` to `Ok(true)`.
- `RunLock`: `acquire` logs `acquire:<git dir>:<item>:<since>` and returns a queued result (default `Ok(None)`); `release` logs `release`.
- `WallClock`: `now` logs `now` and returns `T1`, `T2`, … (`Tn` = `Timestamp::from_unix_millis(1796565787119 + n)`).
- `ItemCheckout`: `run(r, progress)` logs `run:<r.dir()>:<r.item()>:<r.base()>:<r.isolated()>`, calls `progress("orq: inner")`, and returns the next queued result (an empty queue panics).
- `progress` logs `say:<line>`.

Names: `P` = `/work/project`; `W` = `/work/project.orq/item-002`; `G` = `/work/project/.git/worktrees/item-002`; `B` = `item/002-rounds-and-sha`; `IP` = `docs/items/item-002-rounds-and-sha.md`; `C` = forty `c`s; `H` = `68d2538787714139583150e290eeaac5d4742506`; `X` = forty `e`s; `M` = `042d9f72856b2055767864d16ee947dea750d7c3`; `U` = `https://github.com/victorassisalves/shipcraft-orchestrator/pull/13`; `RUN` = `ItemRun::new(SPEC, B, Some(".shipcraft/locks/66a3beb6a1da.json"), 13, U, H, M)`; `REF` = `Refusal::new("orq", "inner", "inner why", "inner next")`. `main@P` = `WorktreeEntry::new(Path::new(P)).with_head(C).with_branch("main")`; `B@W(h)` = `WorktreeEntry::new(Path::new(W)).with_head(h).with_branch(B)`. Errors are written in full, for example `ToolError::Failed { what: "git worktree remove".into(), detail: "d".into() }`. Every call is `run_in_worktree("/work/project", "002", "main", …)`. In the logs below, the names stand for their values.

Sequences:
- `LOCKED` = `git_dir:W`, `now`, `acquire:G:002:<T1>`.
- `GONE` = `list`, `remove:W`, `release`, `say:orq: worktree W removed; B stays`.
- `K` = `say:orq: worktree W kept for B; run the Next line's commands in W (git switch main fails there), then go on with orq run /work/project 002 --worktree; to start over, once no orq run or session uses it: git worktree remove W && git branch -D B (this drops every commit on B)`.
- `MADE` = `load:002`, `root`, `list`, `branch_exists:B`, `changed`, `holds:main:IP`, `add:W:B:main`, `say:orq: worktree W created for B from main`, `list`, `run:W:002:main:true`, `say:orq: inner`.

1. A fresh item is made, run and removed. Lists: `[main@P]`, then `[main@P, B@W(C)]`, then `[main@P, B@W(H)]`. The run returns `Ok(RUN)`.
   - The result is `Ok(RUN)`.
   - The log is exactly `MADE`, `LOCKED`, `GONE`.
2. `W` comes from the main record, not the project. `root()` returns `/work/side`. Lists: `[main@P, WorktreeEntry::new(Path::new("/work/side")).with_head(C).with_branch("item/side")]`, then the same plus `B@W(C)`, then the same plus `B@W(X)`. The run returns `Err(REF)`.
   - The log is exactly `MADE`, `LOCKED`, `list`, `release`, `K` (the head moved to `X`).
   - The result is `Err(REF)`.
3. An existing branch with no record. `branch_exists` returns `Ok(true)`. Lists as in criterion 1. The run returns `Ok(RUN)`.
   - The log is exactly `load:002`, `root`, `list`, `branch_exists:B`, `changed`, `holds:B:IP`, `add:W:B:-`, `say:orq: worktree W created for B`, `list`, `run:W:002:main:true`, `say:orq: inner`, `LOCKED`, `GONE`. No `delete_branch`.
4. `W` is reused. Lists: `[main@P, B@W(C)]`, then `[main@P, B@W(H)]`. The run returns `Ok(RUN)`; the result is `Ok(RUN)`.
   - (a) The log is exactly `load:002`, `root`, `list`, `say:orq: worktree W reused for B`, `run:W:002:main:true`, `say:orq: inner`, `LOCKED`, `GONE`. No `branch_exists`, `changed`, `holds` or `add`.
   - (b) With `root()` returning `W` (orq run from inside `W`): the same log.
   - (c) Criterion 4 (a)'s lists, called as `run_in_worktree("/work/project", "docs/items/item-002-rounds-and-sha.md", "main", …)`. With the run returning `Ok(RUN)`, the log is exactly `load:docs/items/item-002-rounds-and-sha.md`, `root`, `list`, `say:orq: worktree W reused for B`, `run:W:002:main:true`, `say:orq: inner`, `LOCKED`, `GONE`, where `LOCKED`'s acquire is `acquire:G:002:<T1>`. With the run returning `Err(REF)`, the log after `say:orq: inner` is `LOCKED`, `release`, `K`, and `K` names `orq run /work/project 002 --worktree`.
5. The old layout. The list is `[WorktreeEntry::new(Path::new(P)).with_head(C).with_branch(B)]`.
   - With the run returning `Ok(RUN)`: the result is `Ok(RUN)`, and the log is exactly `load:002`, `root`, `list`, `say:orq: item/002-rounds-and-sha is checked out in /work/project; orq run goes on there, without a worktree`, `run:/work/project:002:main:false`, `say:orq: inner`.
   - With the run returning `Err(REF)`: the result is `Err(REF)`, and the log is the same six lines.
   - (c) `root()` returning `/work/other`, the list `[main@P, WorktreeEntry::new(Path::new("/work/other")).with_head(C).with_branch(B)]`, called as `run_in_worktree("/work/other-link", "002", "trunk", …)`, and the run returning `Ok(RUN)`. The result is `Ok(RUN)`, and the log is exactly `load:002`, `root`, `list`, `say:orq: item/002-rounds-and-sha is checked out in /work/other; orq run goes on there, without a worktree`, `run:/work/other-link:002:trunk:false`, `say:orq: inner`.
6. The branch in a third checkout. The list is `[main@P, WorktreeEntry::new(Path::new("/work/other")).with_head(C).with_branch(B)]`.
   - The result is exactly `orq refused: item/002-rounds-and-sha is checked out in /work/other`, `Why: orq run --worktree runs an item in the project checkout given or in its own worktree /work/project.orq/item-002, never in another checkout`, `Next: run orq run /work/other 002 --worktree to go on there, or switch /work/other to another branch, then run orq run /work/project 002 --worktree again`.
   - The log is exactly `load:002`, `root`, `list`.
7. A prunable record. The list is `[main@P, B@W(C).with_prunable()]`.
   - The result is exactly `orq refused: the worktree of item/002-rounds-and-sha is gone: /work/project.orq/item-002`, `Why: its folder was deleted, and git still lists it, so git refuses to check item/002-rounds-and-sha out anywhere else`, `Next: run git worktree remove /work/project.orq/item-002 (the folder is already gone; it drops only this record, and item/002-rounds-and-sha and its commits stay), then run orq run /work/project 002 --worktree again`.
   - The log is exactly `load:002`, `root`, `list`. A prunable record of `B` at another path gives the same refusal with that path.
8. A locked record. The list is `[main@P, B@W(C).with_locked("initializing")]`.
   - The result is exactly `orq refused: the worktree of item/002-rounds-and-sha is locked (initializing): /work/project.orq/item-002`, `Why: git refuses to remove or reuse a locked worktree, and the reason initializing means a git worktree add was cut short`, `Next: if the reason is initializing, run git worktree unlock /work/project.orq/item-002 && git worktree remove --force /work/project.orq/item-002 (item/002-rounds-and-sha and its commits stay), then run orq run /work/project 002 --worktree again; otherwise ask whoever locked it`.
   - The log is exactly `load:002`, `root`, `list`.
9. `W` holds another checkout. The log is exactly `load:002`, `root`, `list` in each sub-case:
   - (a) The list `[main@P, WorktreeEntry::new(Path::new(W)).with_head(C).with_branch("other")]`: the result is exactly `orq refused: /work/project.orq/item-002 is a worktree of other, not of item/002-rounds-and-sha`, `Why: orq makes item 002's worktree at /work/project.orq/item-002, and git keeps that folder for another checkout`, `Next: keep or move any work in /work/project.orq/item-002 (git -C /work/project.orq/item-002 status, git -C /work/project.orq/item-002 log), then run git worktree remove /work/project.orq/item-002 and orq run /work/project 002 --worktree again`.
   - (b) The list `[main@P, WorktreeEntry::new(Path::new(W)).with_head(C).with_prunable()]` (detached, folder gone): the same, with the first line `orq refused: /work/project.orq/item-002 is a worktree of a detached HEAD, not of item/002-rounds-and-sha`.
10. Kept after the merge. Criterion 4 (a)'s setup, with the result `Ok(RUN)` in each sub-case. The log after `say:orq: inner` is exactly:
    - (a) with the last list `[main@P, B@W(X)]`: `LOCKED`, `list`, `release`, `say:orq: worktree W kept: it is not on B at the merged head 68d2538787714139583150e290eeaac5d4742506`. No `remove`.
    - (b) with `acquire` returning `Ok(Some(RunHolder::new("/work/project/.git/worktrees/item-002/orq/run.lock").with_pid(4242)))`: `LOCKED`, `say:orq: worktree W kept: another orq run holds it (/work/project/.git/worktrees/item-002/orq/run.lock)`. No `list`, `remove` or `release`.
    - (c) with `remove` returning `Err(ToolError::Failed { what: "git worktree remove".into(), detail: "exit 128: fatal: '/work/project.orq/item-002' contains modified or untracked files, use --force to delete it".into() })`: `LOCKED`, `list`, `remove:W`, `release`, `say:orq: worktree W kept: git worktree remove failed: exit 128: fatal: '/work/project.orq/item-002' contains modified or untracked files, use --force to delete it`.
    - (d) with `worktree_git_dir` returning `Err(ToolError::Missing { program: "git".into() })`: `git_dir:W`, `say:orq: worktree W kept: git is not installed or not on PATH`. No `now`, `acquire` or `release`.
    - (e) with `remove` returning `Err(ToolError::Refused(Refusal::new("git", "w is locked", "y", "z")))`: `LOCKED`, `list`, `remove:W`, `release`, `say:orq: worktree W kept: w is locked`.
11. Removed after a refusal that left no commit. The run returns `Err(REF)`, and the result is `Err(REF)`. Lists: `[main@P]`, `[main@P, B@W(C)]`, `[main@P, B@W(C)]`.
    - (a) `branch_exists` `Ok(false)`: the log is exactly `MADE`, `LOCKED`, `list`, `remove:W`, `release`, `delete_branch:B:<C>`, `say:orq: worktree W removed and B deleted: the run left no commit there; follow the refusal's Next on main, not on B, then run orq run /work/project 002 --worktree`.
    - (b) `branch_exists` `Ok(true)`: the log after `say:orq: inner` is `LOCKED`, `list`, `remove:W`, `release`, `say:orq: worktree W removed: the run left no commit there; B stays`. No `delete_branch`.
    - (c) as (a), with `delete_branch` returning `Err(ToolError::Failed { what: "git update-ref".into(), detail: "exit 1: error: cannot lock ref".into() })`: the last line is `say:orq: worktree W removed; B kept: git update-ref failed: exit 1: error: cannot lock ref`.
12. Kept after a refusal. The run returns `Err(REF)`, and the result is `Err(REF)` in each sub-case. The log after `say:orq: inner` is exactly:
    - (a) criterion 11 (a)'s setup with the third list `[main@P, B@W(X)]`: `LOCKED`, `list`, `release`, `K`.
    - (b) criterion 4 (a)'s setup (`W` reused): `LOCKED`, `release`, `K`. No `list`.
    - (c) criterion 11 (a)'s setup with `acquire` returning `Ok(Some(RunHolder::new("/work/project/.git/worktrees/item-002/orq/run.lock")))`: `LOCKED`, `say:orq: worktree W kept: another orq run holds it (/work/project/.git/worktrees/item-002/orq/run.lock)`. No `K`, `list`, `remove`, `release` or `delete_branch`.
    - (d) criterion 11 (a)'s setup with `remove` returning `Err(ToolError::Failed { what: "git worktree remove".into(), detail: "d".into() })`: `LOCKED`, `list`, `remove:W`, `release`, `K`. No `delete_branch`.
    - (e) criterion 11 (a)'s setup with the second list returning `Err(ToolError::Failed { what: "git worktree list".into(), detail: "d".into() })` (`C` unknown): `LOCKED`, `release`, `K`. The log before `run:` is `MADE`'s.
13. Refusals before the add. Each result is exactly the three lines given, and no `add`, no `run` and no `say:` line is logged, except in (f):
    - (a) `load` returning `Err(ItemError::NotFound { item: "002".into() })`: `orq refused: item 002 not found`, `Why: no file in docs/items matches it`, `Next: give the item's id as in docs/items/item-<id>-*.md, or the path to its file`. The log is `load:002`.
    - (b) `SPEC` with no path (`ItemSpec::new(…)` without `with_path`): `orq refused: item 002 has no file path`, `Why: the branch name and the session's prompt are made from the item file's path`, `Next: give the item's id or the path to its file inside the project`.
    - (c) `root` returning `Err(ToolError::Failed { what: "git rev-parse".into(), detail: "d".into() })`: `orq refused: git rev-parse failed`, `Why: d`, `Next: fix what git rev-parse reported, then run again`.
    - (d) the first `list` returning `Err(ToolError::Failed { what: "git worktree list".into(), detail: "d".into() })`: the same with `git worktree list`.
    - (e) the first `list` returning `Ok(vec![])`: `orq refused: git worktree list failed`, `Why: git listed no worktree`, `Next: fix what git worktree list reported, then run again`.
    - (f) `add` returning `Err(ToolError::Failed { what: "git worktree add".into(), detail: "/work/project.orq/item-002 already exists".into() })`: `orq refused: git worktree add failed`, `Why: /work/project.orq/item-002 already exists`, `Next: fix what git worktree add reported (move or delete /work/project.orq/item-002 if nothing in it is yours), then run orq run /work/project 002 --worktree again`. The log ends `add:W:B:main`, with no `say:` line and no `run`.
14. The item file before the add. The first list is `[main@P]`.
    - (a) `changed_paths` returning `Ok(vec!["README.md".into(), IP.into()])`: the result is exactly `orq refused: item file docs/items/item-002-rounds-and-sha.md has changes in /work/project`, `Why: orq makes the item's worktree from main's commit, so the sessions would read the committed item file, not these changes`, `Next: commit docs/items/item-002-rounds-and-sha.md on main, then run orq run /work/project 002 --worktree again`. The log is exactly `load:002`, `root`, `list`, `branch_exists:B`, `changed`.
    - (b) `holds` returning `Ok(false)`: the result is exactly `orq refused: item file docs/items/item-002-rounds-and-sha.md is not committed on main`, `Why: orq makes the item's worktree from main, and the sessions read the item file there`, `Next: commit docs/items/item-002-rounds-and-sha.md on main, then run orq run /work/project 002 --worktree again`. The log ends `changed`, `holds:main:IP`.
    - (c) `changed_paths` returning `Ok(vec!["README.md".into(), "scratch.txt".into()])` (the person's other work), lists and run as criterion 1: the log is criterion 1's.

### In `orq-adapter-git` (`crates/orq-adapter-git/tests/git_worktrees.rs`)

`P` is a repository made by the helper with one commit on `main`. Paths are canonical.

15. `list` reads every record kind. From `P`: `git worktree add -b side '<case>/wt one' main`, `git worktree add --detach <case>/det main`, `git worktree add -b gone <case>/gone main`, `git worktree add -b lk <case>/lk main`, `git worktree lock --reason initializing <case>/lk`, then the folder `<case>/gone` deleted.
    - `list()` is exactly `[P on main at HEAD, <case>/det with the head and no branch, <case>/gone on gone at HEAD and prunable, <case>/lk on lk at HEAD and locked "initializing", <case>/wt one on side at HEAD]`, as `WorktreeEntry` values (git lists the main worktree first, then the linked ones sorted by path, fact 15). No other record is prunable or locked.
    - On a folder of the case that is not a repository, `list()` is `Failed` with `what` `git worktree list`.
16. `add`:
    - (a) `add(<case>/a, "item/1-a", Some("main"))` is `Ok`; `<case>/a` is on `item/1-a` (`symbolic-ref HEAD` is `refs/heads/item/1-a`) at `main`'s tip.
    - (b) In a second repository of the case, made by the helper: a second commit on a branch `other`, then a tag `main` at that commit (`git tag main refs/heads/other`). `add(<case>/t, "item/3-t", Some("main"))` starts `item/3-t` at `refs/heads/main`'s tip, not at `refs/tags/main`'s. Every setup and assertion command names `refs/heads/main` and `refs/tags/main` in full.
    - (c) With `git branch side2` made: `add(<case>/b, "side2", None)` is `Ok`, and `<case>/b` is on `side2`, not detached.
    - (d) `<case>/full` holding a file: `add(<case>/full, "item/2-b", Some("main"))` is `Failed` with `what` `git worktree add` and a `detail` that contains `already exists`; `refs/heads/item/2-b` does not exist, and `<case>/full` holds only its file.
    - (e) `add(<case>/c, "side2", Some("main"))` (the branch exists) is `Failed` with `what` `git worktree add`; no record at `<case>/c`.
17. `remove`:
    - (a) With `.gitignore` holding `ignored/` committed on `main` before the add, a worktree at `<case>/p.orq/item-1` whose only change is an ignored file (`ignored/f` written): `remove` is `Ok`; the folder is gone, `<case>/p.orq` is gone, and `list()` has no record of it.
    - (b) Worktrees at `<case>/q.orq/item-1` and `<case>/q.orq/item-2`: `remove(<case>/q.orq/item-1)` is `Ok`; `<case>/q.orq` and `<case>/q.orq/item-2` still exist.
    - (c) A worktree with an untracked file: `remove` is `Failed` with `what` `git worktree remove`; the folder, the file and the record stay.
    - (d) A worktree with a changed tracked file: the same as (c).
18. `worktree_git_dir`: worktrees at `<case>/x/item-9` and `<case>/y/item-9` give two different paths, each equal to what `git rev-parse --path-format=absolute --git-dir` prints in that worktree, both under `P/.git/worktrees/`.
19. `delete_branch`: branch `d` at commit `C1`, with a second commit `C2` on `main`.
    - `delete_branch("d", C2)` is `Failed` with `what` `git update-ref`, and `d` still points at `C1`.
    - `delete_branch("d", C1)` is `Ok`, `refs/heads/d` does not exist, and `main` still points at `C2`.
20. `holds`: `P` has `docs/a.md` committed on `main`, `docs/b.md` committed only on a branch `other`, and `docs/c.md` written but not committed.
    - `holds("main", "docs/a.md")` is `Ok(true)`.
    - `holds("main", "docs/b.md")`, `holds("main", "docs/c.md")`, `holds("main", "docs")` (a folder) and `holds("main", "/docs/a.md")` are `Ok(false)`; `holds("other", "docs/b.md")` is `Ok(true)`.
    - `holds("nobranch", "docs/a.md")` is `Failed` with `what` `git ls-tree`.

### In `orq-cli` (`crates/orq-cli/tests/run_worktree.rs`)

The setup is `run_resume.rs`'s `mechanical` module (item 901, `prepare(c, "committed")`, `gh_fake`, `command`, `expected`), copied, with every guard that names the project naming `W` instead (test safety above). The copied `expected` takes the head `g` as a parameter, given as `c.git(&["rev-parse", B])` here, instead of reading the project's HEAD. `W` = `<case root>/project with spaces.orq/item-901`, `B` = `item/901-readme-word`, `<P>` = the project path as `command` gives it. `command` gets the argument `--worktree` after `901`. The project's HEAD after the setup is `BASE`. In criteria 21 to 23 and 27, after the setup and before the run, the project gets the person's own work: `README.md` changed to `the person's edit\n` (not committed) and an untracked `scratch.txt` holding `mine\n`. "The project is untouched" then means: `branch --show-current` is `main`, `rev-parse HEAD` is `BASE`, `status --porcelain=v1 --untracked-files=all` is exactly ` M README.md` and `?? scratch.txt`, and both files hold the same bytes as before.

21. A fresh item runs in its worktree and the worktree goes.
    - Exit 0 and empty stderr.
    - Stdout is exactly: `orq: worktree <W> created for <B> from main`, `orq: item 901: <TITLE>`, `orq: resuming item 901 at green on <B>`, then `expected(c, g)` from its third line (`orq: mechanical lane: …`) to `orq: done: item 901`, then `orq: worktree <W> removed; <B> stays`.
    - The project is untouched, and `worktree list --porcelain` has one record. (Without `--worktree`, item 006 refuses this dirty project.)
    - `W` and `<case root>/project with spaces.orq` do not exist.
    - `refs/heads/<B>` exists, `rev-list --count main..<B>` is 1, and `show <B>:README.md` is `the word`.
    - `claude.runs` is `run\n`; the fake claude, `shipcraft` and `gh` exited 0 (their guards passed in `W`).
    - The project's `.git/orq/journal.jsonl` holds exactly two rows: the start and the `ok` end of `(901, green, 1)`.
    - `tmp` is empty.
22. A refusal before any session removes what the run made. As 21, with `.shipcraft.toml` rewritten without its line `green = "claude"` and committed on `main` as a second commit `chore: no green role` after `prepare` (so `BASE` is that commit).
    - Exit 1. Stdout is exactly `orq: worktree <W> created for <B> from main` and `orq: worktree <W> removed and <B> deleted: the run left no commit there; follow the refusal's Next on main, not on <B>, then run orq run <P> 901 --worktree`.
    - Stderr is exactly `orq refused: no green role in .shipcraft.toml [roles]`, `Why: the item's lane needs a green session, and nobody types a role`, `Next: set green in .shipcraft.toml [roles], then run again`.
    - `W`, `<case root>/project with spaces.orq` and `refs/heads/<B>` do not exist. The project is untouched.
    - `claude.runs` and `codex.runs` do not exist, and the project's `.git/orq/journal.jsonl` does not exist.
23. A refused run keeps its worktree, and the next run resumes there. As 21, with the `gh` fake edited as `run_resume.rs`'s `killed_merge_wait_reuses_open_pr_without_repeating_ci_review_or_session` edits it (`1)` becomes `1|3)`, `2)` becomes `4)`), except that the new view `2)` serves `fixtures/pr-view-13-closed-made.json` (with the head put in, as the other views do). The merge wait then refuses at once (`PR #13 was closed without a merge`, item 009). A failed `gh` read would not do: the wait reads again up to 5 times, 30 s apart.
    - The first run exits 1. Its stdout's first line is `orq: worktree <W> created for <B> from main` and its last line is `orq: worktree <W> kept for <B>; run the Next line's commands in <W> (git switch main fails there), then go on with orq run <P> 901 --worktree; to start over, once no orq run or session uses it: git worktree remove <W> && git branch -D <B> (this drops every commit on <B>)`. Its stderr is exactly three lines, the first `orq refused: PR #13 was closed without a merge`. `W` exists, on `<B>`, one commit after `main`. The project is untouched.
    - The second run exits 0. Its stdout is exactly `orq: worktree <W> reused for <B>`, `orq: item 901: <TITLE>`, `orq: resuming item 901 at pr on <B>`, then `expected(c, g)` from `orq: pr #13 …` to `orq: done: item 901`, then `orq: worktree <W> removed; <B> stays`.
    - `claude.runs` is `run\n`, and `shipcraft.calls` holds `pr` once. `W` and `<case root>/project with spaces.orq` do not exist.
24. The old layout. `prepare(c, "committed")` with run_support's own guards (naming the project), then `git switch -c <B>` in the project.
    - Exit 0, empty stderr.
    - Stdout is exactly `orq: <B> is checked out in <project>; orq run goes on there, without a worktree`, `orq: item 901: <TITLE>`, `orq: resuming item 901 at green on <B>`, then `expected(c, g)` from its third line to `orq: done: item 901`.
    - The project is on `<B>`, one commit after `main`. `<case root>/project with spaces.orq` does not exist. `worktree list --porcelain` has one record.
25. A deleted worktree folder is refused. The setup, then `git worktree add -b <B> <W> refs/heads/main` in the project, then `W` deleted with `fs::remove_dir_all`.
    - Exit 1, empty stdout, and stderr exactly `orq refused: the worktree of item/901-readme-word is gone: <W>`, `Why: its folder was deleted, and git still lists it, so git refuses to check item/901-readme-word out anywhere else`, `Next: run git worktree remove <W> (the folder is already gone; it drops only this record, and item/901-readme-word and its commits stay), then run orq run <P> 901 --worktree again`.
    - `refs/heads/<B>` still exists. `shipcraft.calls`, `claude.runs` and `codex.runs` do not exist.
26. The flag and the dry run. The setup's guards name the project (test safety).
    - `orq run <P> 901 --worktree --dry-run` and `orq run <P> 901 --dry-run --worktree` each exit 0 with stdout equal to `orq run <P> 901 --dry-run`'s and empty stderr. `<case root>/project with spaces.orq` does not exist afterwards.
    - `orq run <P> 901 --worktrees` exits 2 with empty stdout and stderr exactly `orq: usage: orq run <project> <item> [--dry-run] | orq --version` and a newline (a control: it passes today).
27. A signal in the worktree names it. Criterion 21's setup, with the fake claude sleeping as in `run_interrupt.rs`. Send SIGINT to orq once `claude.runs` exists.
    - Exit 130. Stderr is item 008's three interrupted lines.
    - Stdout's last line is exactly `orq: worktree <W> kept for <B>; run the Next line's commands in <W>, not in <P> (there, git stash and git reset act on your own work), then go on with orq run <P> 901 --worktree`.
    - `W` exists on `<B>`. The project is untouched.

Which case is which rule's boundary (red.md's "two cases per rule"):
- criterion 2 is the boundary of `W`'s place (the main record, not the project);
- criterion 3 is criterion 1's boundary for the branch (`None`, no delete);
- criterion 4 (b) is row 5 against row 6 (`W` before the project);
- criteria 6 to 9 are choice 4's refusal rows, criterion 5 its old-layout row;
- criterion 10 (a) is criterion 1's boundary for the merged head, (b) for the lock;
- criterion 12 (a), (b) and (e) are criterion 11's boundaries (a commit, a reused worktree, an unknown start);
- criterion 14 (c) is the boundary of (a) (other changed files);
- criterion 16 (b) and (d) are `add`'s boundaries (the tag, the branch git alone would leave);
- criterion 17 (a) is `remove`'s boundary for ignored files, (b) for the parent folder;
- criterion 19's first call is `delete_branch`'s boundary;
- criterion 20's `other` branch is `holds`'s boundary;
- criterion 24 is criterion 21's boundary (no worktree made), and criterion 26's `--worktrees` is the flag's;
- criterion 4 (c) is the boundary of the item argument (the id, not the argument as given); criterion 5 (c) is row 6's boundary: `root()`, not the main record or the argument, picks the row, and `dir` is the argument as given.

### Locked cases the change could affect

None changes, and none is expected to fail:
- Every locked binary case runs `orq` without `--worktree` (fact 16), and orq-cli's path without the flag is unchanged: the same ports, the same entry point (`run_with_fixes`), the same lines. The usage line is unchanged, so `run_red.rs` line 227 passes, and `--bogus`, `-x`, `-h` and `-` stay usage errors (`run_dry_run.rs`, `short_flags.rs`).
- `run_dry_run.rs` and every `--dry-run` case: the dry run is unchanged (choice 12).
- `orq-core`: no existing entry point, port or type changes. `ItemRun::new` and the new types are additions. No locked file that glob-imports `orq_core` calls a method on a type that implements the new traits (fact 16).
- `orq-adapter-git`: the existing `VcsRead`, `VcsWrite`, `VcsHistory`, `VcsDirs` and `VcsRange` methods are unchanged (`git_cli.rs`, `git_dirs.rs`, `git_history.rs`, `git_range.rs`, `git_tags.rs`). `worktree_git_dir` does not clash with `VcsDirs::git_dir` (choice 11).
- `orq-arch`'s blueprint test: no new crate and no new dependency.

The cases that would break if the default changed are listed in fact 16. A later item changes them.

## Expected size

29 new test cases are planned, at most 36, and no changed case. Budget per criterion:
- criteria 1, 2, 3, 6, 7, 8 and 9: 1 case each (7);
- criteria 4, 5, 10, 11, 12, 13 and 14: at most 2 each (14);
- criteria 15, 18, 19 and 20: 1 each (4); criteria 16 and 17: at most 2 each (4);
- criteria 21, 22, 23, 24, 25, 26 and 27: 1 each (7).

That is at most 36, under the item's limit of 36. The RED may split a criterion's sub-cases into more cases within that limit. If it cannot cover a criterion within it, it stops before `shipcraft red` and reports. If the item must be split, the removal (choices 6 and 7: the tails of criteria 1 to 4, criteria 10, 11, 12, 17 and 19, and the removal lines of criteria 21 to 23) moves to item 018, and this item keeps the worktree made, reused and kept.

## Review round 1 (PR 24)

Codex's review found one Blocking finding: an item file committed outside `docs/items` (for example `plans/item-901-word.md`, given by its path) works without `--worktree`, but with it the inner run gets only the id, so it refuses `item 901 not found`, both in `W` and in row 6. The orq fix session changed nothing, because the fix needs new tests (item 015 choice 1), so this round is a new RED and a GREEN on the item's branch. Behavior step 6, row 6 and `CheckoutRun::item`'s doc above now say what the inner run gets. The new cases, in new test files (no locked file changes; criterion 4 (c) keeps its id, because its file is under `docs/items`):

28. In `orq-core` (`crates/orq-core/tests/run_in_worktree_paths.rs`, copying the fakes of the locked `run_in_worktree.rs`):
    - (a) Criterion 4 (a)'s lists, with `load` returning the item 002 spec `.with_path("plans/item-002-rounds-and-sha.md")`, called as `run_in_worktree("/work/project", "/work/project/plans/item-002-rounds-and-sha.md", "main", …)` and the run returning `Ok(RUN)`: the log is exactly `load:/work/project/plans/item-002-rounds-and-sha.md`, `root`, `list`, `say:orq: worktree W reused for B`, `run:W:plans/item-002-rounds-and-sha.md:main:true`, `say:orq: inner`, `LOCKED`, `GONE`.
    - (b) Criterion 5 (a)'s old-layout list, with the same spec and call: the result is `Ok(RUN)`, and the run line is `run:/work/project:/work/project/plans/item-002-rounds-and-sha.md:main:false`.
29. In `orq-cli` (`crates/orq-cli/tests/run_worktree_paths.rs`, copying criterion 21's setup from the locked `run_worktree.rs`): the item file is `plans/item-901-readme-word.md` (the setup's item file, moved there and committed on `main` before the run) and the argument is its absolute path. `orq run <P> <P>/plans/item-901-readme-word.md --worktree` exits 0 with empty stderr, its stdout's first line is `orq: worktree <W> created for <B> from main` and its last two lines are `orq: done: item 901` and `orq: worktree <W> removed; <B> stays`, and the project is untouched.

Budget for this round: 3 cases (criterion 28: at most 2; criterion 29: 1).

## Review round 2 (PR 24)

Codex's second review found one Blocking finding: round 1's rule still replaced a path under `docs/items/` with the id. A file in a subfolder (`docs/items/group/item-901-word.md`), given by its path while `docs/items/item-901-word.md` also exists, made the inner run load the other file and send the wrong item to the agent. Behavior step 6 and `CheckoutRun::item`'s doc above now carry round 2's rule: the id only when the argument is an id, else the file's path relative to the project.

This changes one locked case of this item (its first lock, closed): criterion 4 (c)'s `Ok` branch in `crates/orq-core/tests/run_in_worktree.rs`. Its run line becomes `run:W:docs/items/item-002-rounds-and-sha.md:main:true`, because its argument is a path. Its `Err` branch and its `K` line (which names the id) do not change, and nothing else in the file changes. Criteria 28 and 29 keep passing (28 (a)'s argument is a path outside `docs/items`, 28 (b) is row 6, 29 gives a path).

30. In `orq-core` (a new file `crates/orq-core/tests/run_in_worktree_nested.rs`, copying the fakes of the locked `run_in_worktree.rs`): criterion 4 (a)'s lists, with `load` returning the item 002 spec `.with_path("docs/items/group/item-002-rounds-and-sha.md")`, called as `run_in_worktree("/work/project", "docs/items/group/item-002-rounds-and-sha.md", "main", …)` and the run returning `Ok(RUN)`: the log is exactly `load:docs/items/group/item-002-rounds-and-sha.md`, `root`, `list`, `say:orq: worktree W reused for B`, `run:W:docs/items/group/item-002-rounds-and-sha.md:main:true`, `say:orq: inner`, `LOCKED`, `GONE`. The same with the argument `002` (an id): the run line is `run:W:002:main:true`.

Budget for this round: 1 changed case (criterion 4 (c)) and at most 2 new cases (criterion 30).
