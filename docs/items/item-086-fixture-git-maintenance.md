# Item 086: test fixtures turn off git's automatic maintenance in every repository they create

Lane: mechanical
Area: *

A mechanical change to the tests only. Every `git commit` in a fixture repository, and every push into a fixture's bare origin, starts git's detached automatic maintenance (`git maintenance run --auto ... --detach`, traced in fact 3). That background process can create and remove `.git/objects/maintenance.lock` while a case compares folder snapshots, and on GitHub's macOS runner it did, in the `orq-cli` status tests. Today only CI stops it, with a system-wide `maintenance.auto false` (`.github/workflows/ci.yml:52-61`), whose own comment calls the lasting fix "the fixtures turning maintenance off (follow-up)" (line 56). A local run, or a machine with another git config, still races. This item makes each fixture repository carry `maintenance.auto = false` and `gc.auto = 0` in its own `config`, set when the fixture creates it: in `init_at` of the four `run_support.rs` copies, and after each of the 16 sites that do not go through `init_at`: 8 bare inits, 1 plain init and 7 clones (fact 2). No product file changes, no assertion and no locked case name changes, and orq's behavior does not change. So there is no RED, no lock and no new test.

Status: draft by Claude. On 2026-12-11 Victor gave the orchestrating session full autonomy over these items: it decides each open point with the recommended default and lists it. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the lane is mechanical. AGENTS.md puts a change on the mechanical lane when it "changes no behavior". No product code creates a repository: `crates/*/src` holds no `git init` and no `git clone` (fact 2), and orq's `worktree add` (`crates/orq-adapter-git/src/lib.rs:701`, 704 and 1170) makes worktrees that share their repository's `config`. The change is setup lines in test fixtures: no assertion and no locked case name changes. 4 setup statements are added inside case functions, at `crates/orq-adapter-git/tests/remote_base.rs` 219, 236 and 322 (cases 9, 10 and 11: `base_state_reads_no_origin_unfetched_current_ahead_and_diverged_without_writes`, 192; `fetch_updates_only_remote_main_even_with_local_branch_refmap_and_tag_config`, 232; `fetch_failures_keep_refs_and_report_first_fatal_line_and_no_origin_skips_fetch`, 301) and `crates/orq-cli/tests/status.rs:755` (`repeated_text_and_json_keep_every_path_unchanged_and_never_fetch`, 736), each before any snapshot of the repository it configures; these four are part of the change, not a case that must change (fact 5). If the session finds any other case that must change to pass, the change is not mechanical: it undoes every edit and stops, as the mechanical prompt says (`crates/orq-core/src/pr/item.rs:40-42`).
- choice 2: the setting lives in each repository's own `config`, written at creation, not in the fixture's `HOME`. A repository's `config` is read by every git that runs in it, whatever its environment: the fixtures' setup commands, orq's own git, and the fake `claude`, `codex` and `shipcraft` scripts that commit. A `<HOME>/.gitconfig` reaches only the processes that get that `HOME`; `crates/orq-adapter-git/tests/remote_base.rs:134` passes it explicitly, and other cases build their own command environments. The owner's request also names the repository config.
- choice 3: both keys. `maintenance.auto = false` stops the detached `git maintenance run --auto` that `commit`, `fetch` and `receive-pack` start (fact 3). `gc.auto = 0` stops `git gc --auto`, which an older git, or a `maintenance.strategy` that runs the `gc` task, still reaches. The existing per-command form in `remote_base.rs` already passes both (`crates/orq-adapter-git/tests/remote_base.rs:118-120`, item 031's fix in 0193105, #50).
- choice 4: one new fixture helper per `run_support.rs` copy, `no_auto_maintenance_at`, named after git's own `--no-auto-maintenance` flag. `init_at` calls it last, so every one of the 99 test files that include `run_support.rs` gets it with no edit (fact 4). The 16 sites outside `init_at` (8 bare inits, 1 plain init and 7 clones) call it right after their `init` or `clone` (Change, step 2). A clone copies no `config` from its origin, so each clone needs the call; `git clone` itself starts no maintenance, so a call right after it is in time (fact 3).
- choice 5: the four `run_support.rs` copies stay four copies, each changed the same way. Merging them into one file or crate is a refactor of its own; ADR-011's support layer (planned item 077) is about product code, not test fixtures.
- choice 6: the three mechanisms already in place stay as they are: `--no-auto-maintenance` on the fixtures' fetches (for example `crates/orq-cli/tests/status_stale_base.rs:193-204`), the `-c maintenance.auto=false -c gc.auto=0` of `sh` in `remote_base.rs` and `remote_base_symlinks.rs` (118-120, 63-65), and item 067's `<HOME>/.gitconfig` in `crates/orq-cli/tests/fixtures/write_set.rs:46-51`, which also covers orq's commits in a case's own `HOME`. Each is now redundant for the repositories this item configures; removing them would grow the diff and touch more locked files for no gain.
- choice 7: CI keeps its system setting (belt and braces). It covers a repository that a fixture creates some other way, such as a new fixture that forgets the helper, or a fake tool script. It does not hide this item's work: the fixtures no longer depend on it, and a local run with no system setting proves that (fact 5, criterion 5). Only its comment changes, so it no longer calls the fixtures' fix a follow-up (Change, step 3). Open decision (a).
- choice 8: the Area line is `*`, as item 075 did for a cross-cutting mechanical change. The four `run_support.rs` copies are included by 99 test files (fact 4), and earlier items that edited the other files used Areas with no common name (items 053 and 066: `pending`; item 060: `worktree, status`; item 061: `base`; item 067: `git, write-set`), so a list of names would not keep the queue from running this item beside one of them. `*` does, and it also covers `.github/workflows/ci.yml`.
- choice 9: the order. No dependency: the facts were read at fd37197 and still hold at cc7d87c (main after #128, which changes docs and a module comment in `crates/orq-cli/src/main.rs` only), so it runs on main as it is. Recommended: before item 077, which also edits `.github/workflows/ci.yml` (its `windows-core` job, `.github/workflows/ci.yml:65-82`, whose comment at 68 names item 077) and runs a long suite on macOS, where this flake was seen. Item 083 also edits `.github/workflows/ci.yml`, in the `windows-core` job too; its hunks do not touch this item's lines 52-56, so there is no textual conflict. Items 077 and 083 are being drafted now; neither is needed first.
- choice 10: not a fix of shipped behavior. The defect is in the tests, not in a release, so there is no `Fixes release:` line and no escape record (the mechanical lane refuses that line anyway, `crates/orq-adapter-item-files/src/lib.rs:362-366`).
- choice 11: the load-sensitive timing tests (Limits, L3) are not touched here. They fail under load, not because of git maintenance, and each needs a reading of its own deadline. Open decision (c).

Open decisions for Victor (the orchestrating session took them as above; each is raised in the PR and can be reversed by a later item):
- (a) CI's system setting (choice 7). Drop it once a guard exists (b), so the macOS job shows a fixture that forgets the helper instead of hiding it. Until then, keep. Note that it sets only `maintenance.auto`, not `gc.auto`.
- (b) A guard. Nothing checks that a new fixture repository gets the helper. A later item could add an `orq-arch` scan of `crates/*/tests` that refuses a `git init` or `git clone` argument list with no `no_auto_maintenance_at` call on the same path in the same function. That is a new failing test, so a behavior item. Recommended: with (a), in one small item.
- (c) The load-sensitive timing tests (Limits, L3): one later item that reads each deadline and gives it a margin, or waits on a condition instead of a clock. Recommended: after this item, as its own behavior item, since longer deadlines change locked cases.

The file is `docs/items/item-086-fixture-git-maintenance.md`, so the branch is `item/086-fixture-git-maintenance`. Run it with plain `orq run`, or a queue entry without `--draft`, from main.

Sources:
- AGENTS.md (the Shipcraft block: the lanes; format and lint), `.github/workflows/ci.yml:31-63` (the `test` job and its maintenance step).
- Items 031 (the stale-base fixtures; their per-command maintenance flags came in 0193105, #50), 067 (the write-set oracle and its `HOME` config, `docs/items/item-067-write-set.md`, Limits L3 and L9), 075 (the form of a mechanical item), 010 (the mechanical session's prompt, `crates/orq-core/src/pr/item.rs:8-55`). ADR-011 (macOS and Linux CI; item 077's support layer).
- Code read at fd37197 (main after item 082 and the docs of #127); every cited line still holds at cc7d87c (#128 changes no cited file):
  - `crates/orq-cli/tests/fixtures/run_support.rs:14-108` (`Case::new` 14-50, `clean_command` 51-70 with `HOME` and the removal of every `GIT_*`, `git_ok` 81-85, `init_at` 86-108); the three adapter copies, which differ from it only by item 073's two lines (`init_at` at 84-106, `init` at 107);
  - the 16 sites of fact 2, and `crates/orq-cli/tests/fixtures/write_set.rs:37-52`;
  - `crates/orq-adapter-git/src/lib.rs:701`, 704, 1047, 1170;
  - `crates/orq-adapter-item-files/src/lib.rs:128-182` and 362-366.

## Discovery card

- Problem:
  - A fixture's commit or push starts git's detached automatic maintenance, which writes under `.git` after the command returns. A case that snapshots a folder, or counts the entries of `.git`, can see `objects/maintenance.lock` appear or vanish. On GitHub's macOS runner the `orq-cli` status tests failed this way, and CI now turns maintenance off machine-wide as a workaround (`.github/workflows/ci.yml:52-61`).
  - Outside CI nothing turns it off: on a developer's machine, or under `shipcraft ci` and the commit hook, which run the suite locally, the race stays.
- Success signal:
  - every repository a fixture creates has `maintenance.auto = false` and `gc.auto = 0` in its own `config` (criteria 2 and 3);
  - with the change, a fixture's commit starts no `git maintenance run` (criterion 4);
  - every test passes, with no assertion changed (criteria 5 and 6).
- Out of this item:
  - orq's own commits in a person's repository: they still start git's maintenance, as item 067's Limits L3 says; that is product behavior, not a fixture's;
  - a guard test (open decision (b)); dropping CI's system setting (open decision (a));
  - the load-sensitive timing tests (Limits, L3; open decision (c)).
- Process:
  - Before the run, the orchestrating session commits this file on main as docs, after `cargo test -p orq-adapter-item-files --locked` passes with it in `docs/items/`.
  - One mechanical session (`crates/orq-core/src/pr/item.rs:8-55`) makes Change's steps 1 to 3, anchoring each edit on the quoted text, runs `cargo fmt`, the clippy command of AGENTS.md and the tests of criterion 5 in one run, and makes one commit, `test: item 086, test fixtures turn off git's automatic maintenance in every repository they create`.

## Measured for this item

Measured at fd37197 in a scratch clone with its own target folder, deleted afterwards, with the pinned toolchain (`rust-toolchain.toml`: 1.99.1) and git 2.54.0. Neither the system nor the global git config of that machine sets `maintenance.auto` or `gc.auto`, so nothing masked the result.

1. Which crates' tests run git. `orq-cli`, `orq-adapter-git`, `orq-adapter-github` and `orq-adapter-shipcraft` start a real git through `run_support.rs`'s `Case`. `orq-core`, `orq-arch` and the `agent`, `journal`, `item-files` and `notify` adapters' tests create no git repository (their `"git"` strings are folder names). No file under `crates/*/tests/fixtures` other than Rust holds `git init` or `git clone`, and neither does any file under `crates/*/src`.
2. Where fixture repositories are created. `grep -rnE '"init"|"clone"' crates --include='*.rs'`, read one by one (23 hits under `crates/*/tests`, none under `crates/*/src`):
   - `init_at` in the four copies: `crates/orq-cli/tests/fixtures/run_support.rs:86-108` (`git init -b main` at 88, then `user.name`, `user.email`, `commit.gpgsign` and `core.hooksPath` at 100-107), and `crates/orq-adapter-{git,github,shipcraft}/tests/fixtures/run_support.rs:84-106`. `init` (109, 107) calls it, and so do 39 more call sites in 31 test files.
   - Outside `init_at`, 16 sites:
     - `crates/orq-adapter-git/tests/remote_base.rs`: 88 (`init --bare -b main`), 94 (`clone`), 219 (`init -b trunk`), 236 (`clone`), 322 (`init --bare -b trunk`), all through `sh` (105-128), which passes `-c maintenance.auto=false -c gc.auto=0` on each setup command but writes nothing into the repository's `config`;
     - `crates/orq-adapter-git/tests/remote_base_symlinks.rs`: 33 (`init --bare`), 39 (`clone`), through the same kind of `sh` (50-73);
     - `crates/orq-cli/tests/pending.rs`: 262 (`init --bare`), 272 (`clone`, then init_at's four keys by hand, 273-282);
     - `crates/orq-cli/tests/status_stale_base.rs`: 109 (`init --bare`), 180 (`clone` in `clone_at`, 178-192, which `p3` and `up` use);
     - `crates/orq-cli/tests/queue_symlinked_refs.rs`: 176 (`init --bare`), 203 (`clone`, "init_at's configuration, without reinitializing the clone", 204);
     - `crates/orq-cli/tests/queue_stale_base.rs`: 193 (`init --bare`), 220 (`clone`, the same comment at 221);
     - `crates/orq-cli/tests/status.rs:755` (`init --bare`, in `repeated_text_and_json_keep_every_path_unchanged_and_never_fetch`, 736).
   - That makes 8 bare inits (`remote_base.rs` 88 and 322, `remote_base_symlinks.rs:33`, `pending.rs:262`, `status_stale_base.rs:109`, `queue_symlinked_refs.rs:176`, `queue_stale_base.rs:193`, `status.rs:755`), 1 plain init (`remote_base.rs:219`) and 7 clones (`remote_base.rs` 94 and 236, `remote_base_symlinks.rs:39`, `pending.rs:272`, `status_stale_base.rs:180`, `queue_symlinked_refs.rs:203`, `queue_stale_base.rs:220`), 16 in all. Four of them sit inside case functions: `remote_base.rs` 219, 236 and 322 (cases 9, 10 and 11) and `status.rs:755` (choice 1).
   - The narrower `grep -rnE '\["(init|clone)"' crates/*/tests --include='*.rs'` gives exactly 20 hits: the 4 `init_at` lines and the 16 sites.
   - Not repositories: the `"init"` of `run_write_set.rs:43`, `run_symlinked_writes.rs:37` and `run_post_checkout_hook.rs:43` in `crates/orq-cli/tests` is a commit message (`commit -m init`); those files create their project with `c.init()` (19, 18, 19). The `worktree add` calls in tests make worktrees of a repository that `init_at` made; a worktree reads its repository's `config`.
3. Which git commands start maintenance (`GIT_TRACE=1`, in a scratch `HOME` with `GIT_CONFIG_NOSYSTEM=1`):
   - `git commit` in a new repository: `run_command: git maintenance run --auto ... --detach` (the flags between vary, for example `--quiet` or `--no-quiet`).
   - `git push` into a bare repository: the receiving side runs `git maintenance run --auto ... --detach` (shown as `remote:`).
   - `git fetch`: the same line, unless `--no-auto-maintenance` is passed.
   - `git init`, `git clone` and `git worktree add`: none.
   - With `maintenance.auto false` and `gc.auto 0` in the repository's own `config` (set with `git config` after `init`), the same `commit`, and the same `push` into a bare repository so configured, print no `maintenance` line.
4. How `run_support.rs` is included: 99 test files in the four crates hold `#[path = "fixtures/run_support.rs"]` under `#[allow(dead_code)]` (`orq-cli` 63 of 71 files, `orq-adapter-git` 20 of 20, `orq-adapter-github` 3 of 3, `orq-adapter-shipcraft` 13 of 15). So a helper that only `init_at` calls raises no `dead_code` warning where `init_at` is unused.
5. The prototype: Change's steps 1 and 2 applied to fd37197 in the scratch clone.
   - `cargo fmt` changes nothing more; `cargo clippy --workspace --all-targets --locked -- -D warnings` passes.
   - `env -u ORQ_SESSION cargo test -p orq-cli -p orq-adapter-git -p orq-adapter-github -p orq-adapter-shipcraft --locked --no-fail-fast` passes in one run: 395 tests in 109 test targets, 0 failed, no test file but the 11 of this item changed.
   - `git diff --numstat`: 48 lines added, none removed, in 11 files under `crates/*/tests` (8 in each `run_support.rs`, 5 in `remote_base.rs`, 2 in each of `remote_base_symlinks.rs`, `pending.rs`, `status_stale_base.rs`, `queue_symlinked_refs.rs` and `queue_stale_base.rs`, 1 in `status.rs`). No assertion and no locked case name changes. 44 added lines are in fixture functions; the other 4 are setup statements inside case functions (`remote_base.rs` 219, 236 and 322; `status.rs:755`), each before any snapshot of the repository it configures: in `remote_base.rs` the new repositories `y`, `p4` and `nomain.git` are made after the case's earlier `snap(&f.p)` checks, and in `status.rs` line 755 comes before `let before = snap(&f.c.root);` (769).
6. Locks. `shipcraft status` on main: `open locks: none`. The 11 files are listed in closed locks (from 14 to 78 lock files each), as every test file is. Closed locks do not hold a file: the lock hook checks open locks only, and the mechanical lane's facts check refuses only lock paths (`crates/orq-core/src/pr/item.rs:413-423`), so adding setup lines inside the four case functions of fact 5 is allowed. 0193105 (#50) changed `remote_base.rs`, `queue_stale_base.rs` and `status_stale_base.rs` the same way with no lock. The mechanical session writes nothing under `.shipcraft/`.

## Choices

1. Why no behavior changes (choice 1). orq's code is not edited. The fixtures' git now skips a background job that writes only under `.git/objects` and `.git/` lock files; no case reads its result (an index, a pack or a commit graph changes no ref, no commit and no file in a work tree). A case that compares snapshots compares them after setup, and the `config` lines are written during setup, before any snapshot (for example `crates/orq-adapter-git/tests/remote_base.rs:210-216`, whose `before` snapshots are taken long after `Fixture::new`).
2. Why the call goes last in `init_at`. `init_at` first proves that `git init` made this repository and that git resolves it (`crates/orq-cli/tests/fixtures/run_support.rs:89-99`) before any further write; the new keys are two more writes of the same kind as the four before them, so they go after them.
3. Why after `git clone` and not `git clone -c`. `clone -c key=value` also writes the keys into the clone's `config`, but the clones in `remote_base.rs` and `remote_base_symlinks.rs` run through `sh`, which puts its own `-c` before the subcommand, and the others repeat a block that already sets keys with `git config` after the clone. One helper called the same way everywhere is simpler to read and to check (criterion 3).

## Change

Every step anchors on the quoted text. Line numbers are at fd37197 and unchanged at cc7d87c.

1. In each of the four copies, `crates/orq-cli/tests/fixtures/run_support.rs` and `crates/orq-adapter-{git,github,shipcraft}/tests/fixtures/run_support.rs`:
   - in `init_at`, after the `for` loop that sets `user.name`, `user.email`, `commit.gpgsign` and `core.hooksPath` (its body is `self.git_ok(repo, &["config", key, value]);`), add the line `self.no_auto_maintenance_at(repo);` as the last statement of `init_at`;
   - right after `init_at`, before `pub fn init(&self) {`, add:

     ```rust
         /// Item 086: git's automatic maintenance stays off in this fixture repository, so no
         /// detached `git maintenance run --auto` or `git gc --auto` writes under it while a case runs.
         pub fn no_auto_maintenance_at(&self, repo: &Path) {
             for (key, value) in [("maintenance.auto", "false"), ("gc.auto", "0")] {
                 self.git_ok(repo, &["config", key, value]);
             }
         }
     ```
2. Right after each of the 16 sites of fact 2 (8 bare inits, 1 plain init and 7 clones), one line that calls the helper on the repository just made, with the `Case` the site already uses:
   - `crates/orq-adapter-git/tests/remote_base.rs`: after `f.sh(&f.o, &["init", "--bare", "-b", "main"]);` add `f.c.no_auto_maintenance_at(&f.o);`; after `f.sh(&f.p, &["clone", f.o.to_str().unwrap(), "."]);` add `f.c.no_auto_maintenance_at(&f.p);`; after `f.sh(&y, &["init", "-b", "trunk"]);` add `f.c.no_auto_maintenance_at(&y);`; after `f.sh(&p4, &["clone", f.o.to_str().unwrap(), "."]);` add `f.c.no_auto_maintenance_at(&p4);`; after `f.sh(&nm, &["init", "--bare", "-b", "trunk"]);` add `f.c.no_auto_maintenance_at(&nm);`.
   - `crates/orq-adapter-git/tests/remote_base_symlinks.rs`: after `f.sh(&f.o, &["init", "--bare", "-b", "main"]);` add `f.c.no_auto_maintenance_at(&f.o);`; after `f.sh(&f.p, &["clone", f.o.to_str().unwrap(), "."]);` add `f.c.no_auto_maintenance_at(&f.p);`.
   - `crates/orq-cli/tests/pending.rs`, in `stale`: after `self.c.git_ok(&origin, &["init", "--bare", "-b", "main"]);` add `self.c.no_auto_maintenance_at(&origin);`; after the statement that ends `.git_ok(&up, &["clone", origin.to_str().unwrap(), "."]);` add `self.c.no_auto_maintenance_at(&up);`.
   - `crates/orq-cli/tests/status_stale_base.rs`: after `f.c.git_ok(&f.o, &["init", "--bare", "-b", "main"]);` add `f.c.no_auto_maintenance_at(&f.o);`; in `clone_at`, after `self.c.git_ok(p, &["clone", self.o.to_str().unwrap(), "."]);` add `self.c.no_auto_maintenance_at(p);`.
   - `crates/orq-cli/tests/queue_symlinked_refs.rs` and `crates/orq-cli/tests/queue_stale_base.rs`, each: in `origin`, after `self.c.git_ok(&o, &["init", "--bare", "-b", "main"]);` add `self.c.no_auto_maintenance_at(&o);`; in `ahead`, after `self.c.git_ok(&up, &["clone", o.to_str().unwrap(), "."]);` add `self.c.no_auto_maintenance_at(&up);`.
   - `crates/orq-cli/tests/status.rs`: after `f.c.git_ok(&origin, &["init", "--bare"]);` add `f.c.no_auto_maintenance_at(&origin);`.
3. `.github/workflows/ci.yml`, the comment above the step `- name: Turn off git auto-maintenance` (lines 52-56, from `# Workaround: the macOS runner's git starts background auto-maintenance` to `# them. The lasting fix is the fixtures turning maintenance off (follow-up).`) becomes:

   ```yaml
         # The fixtures turn git's auto-maintenance off in each repository they
         # create (item 086): on the macOS runner its .git/objects/maintenance.lock
         # came and went while the orq-cli status tests compared folder snapshots.
         # This machine-wide setting stays as a second layer, for a repository a
         # fixture makes some other way (item 086, choice 7). It is system-wide
         # because the fixtures replace HOME and drop GIT_*.
   ```

   The step itself does not change.

Nothing else changes: no file under `crates/*/src`, no `Cargo.toml` or `Cargo.lock`, no assertion, no case body but the four setup lines of step 2 inside cases (`remote_base.rs` 219, 236, 322; `status.rs:755`), nothing under `.shipcraft/`, and no doc but this item's file.

## Coverage map

| Changed fixture | Cases that run it |
|---|---|
| `init_at` and `no_auto_maintenance_at`, four copies | every case that calls `init_at` or `init`, in the 99 files of fact 4 (39 direct call sites besides `init`) |
| `remote_base.rs` 88, 94 | every case of `remote_base.rs` (through `Fixture::new`) |
| `remote_base.rs` 219, 236, 322 | cases 9, 10 and 11, which hold those lines (`base_state_reads_no_origin_unfetched_current_ahead_and_diverged_without_writes`, 192; `fetch_updates_only_remote_main_even_with_local_branch_refmap_and_tag_config`, 232; `fetch_failures_keep_refs_and_report_first_fatal_line_and_no_origin_skips_fetch`, 301; the `y`, `p4` and `nomain.git` repositories) |
| `remote_base_symlinks.rs` 33, 39 | every case of `remote_base_symlinks.rs` |
| `pending.rs` 262, 272 | the cases that call `stale` (for example `stale_base_is_one_project_wait_only_when_it_holds_a_fresh_now_item`, 572) |
| `status_stale_base.rs` 109, 180 | every case of `status_stale_base.rs` |
| `queue_symlinked_refs.rs` 176, 203; `queue_stale_base.rs` 193, 220 | the cases that call `origin` and `ahead` (for example `stale_base_holds_fresh_but_resumes_and_never_moves_local_branches`, `queue_stale_base.rs:289`) |
| `status.rs` 755 | `repeated_text_and_json_keep_every_path_unchanged_and_never_fetch` (736) |

No case is added, and no assertion or case name changes; the four cases with a setup line in their body are cases 9, 10 and 11 of `remote_base.rs` and the `status.rs` case above. Each row's cases pass before and after (fact 5).

## Limits and open points for later items (not tested here)

- L1: a fixture repository made after this item by a new test, or by a fake tool script, gets no setting unless it calls the helper or `init_at` (open decision (b)). CI's system setting still covers `maintenance.auto` there (choice 7).
- L2: orq's own commits, stashes and worktree adds in a person's repository start git's maintenance as before (item 067, Limits L3). In the tests they no longer do in a repository made by a fixture, which hides that from the write-set snapshots as `write_set.rs`'s `HOME` config already did.
- L3: load-sensitive timing tests seen flaky, not touched here (open decision (c)). Each failed under load (a full parallel run, or GitHub's runners) and passed when run again:
  - `orq-adapter-agent`: `session_group_wait::claude_timeout_waits_for_group_and_leaves_no_folder` (`crates/orq-adapter-agent/tests/session_group_wait.rs:158`) and `process::timeout_kills_the_group_and_cleans_codex_output_directory` (`crates/orq-adapter-agent/tests/process.rs:12`); the other cases of `session_group_wait.rs` (135, 150, 173) wait on a session group the same way;
  - `orq-cli`: `run_fix` (`crates/orq-cli/tests/run_fix.rs`, its signal and fix-round cases, 997-1105); `run_merge_wait_worktree::zero_wait_keeps_worktree_and_all_personal_changes` (`crates/orq-cli/tests/run_merge_wait_worktree.rs:508`); `queue_slots::killed_runner_keeps_session_slot_until_surviving_session_group_ends` (`crates/orq-cli/tests/queue_slots.rs:501`, failing at its assertion near 563, where a second item started while the surviving session group should still hold the slot).
- L4: `gc.auto = 0` and `maintenance.auto = false` do not stop a maintenance that a person scheduled with `git maintenance start`; the fixtures' `HOME` holds no schedule, and a system scheduler runs on registered repositories only.
- L5: the clone comments at `crates/orq-cli/tests/queue_symlinked_refs.rs:204` and `crates/orq-cli/tests/queue_stale_base.rs:221` ("init_at's configuration, without reinitializing the clone") stay as they are, though `init_at` now also sets the maintenance keys through the separate helper call that follows; harmless, and left to avoid more edits in locked files.

## Acceptance criteria (countable)

The mechanical lane adds no test. Each criterion is a check the session runs, or a fact of the diff.

1. `cargo fmt --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` pass.
2. Each of the four `run_support.rs` copies holds `pub fn no_auto_maintenance_at(&self, repo: &Path)` exactly once, setting `maintenance.auto` to `false` and `gc.auto` to `0` with `git config`, and its `init_at` calls it once, as its last statement.
3. `grep -rnE '\["(init|clone)"' crates/*/tests --include='*.rs'` lists exactly 20 lines: the four `init_at` lines and the 16 sites of fact 2 (8 bare inits, 1 plain init and 7 clones). Run it at the base first: any other hit is a site this item does not list, and the session stops (choice 1). Each of the 16 is followed, on its next statement, by a `no_auto_maintenance_at` call on the same path.
4. A manual check, not committed: in a scratch folder with `GIT_CONFIG_NOSYSTEM=1` and an empty `HOME`, a repository made by `git init` then `git config maintenance.auto false` and `git config gc.auto 0` (as the helper does), with `GIT_TRACE=1 git -c user.name=t -c user.email=t@example.invalid commit --allow-empty -m x`, prints no line holding `maintenance run`; without the two keys, it prints one (fact 3).
5. In one run, `env -u ORQ_SESSION cargo test -p orq-cli -p orq-adapter-git -p orq-adapter-github -p orq-adapter-shipcraft --locked` passes, with no assertion and no case name changed (the four crates whose tests change; fact 5).
6. `git diff --stat` against the base lists only the 11 files of fact 5 and `.github/workflows/ci.yml`. No file under `crates/*/src` or `.shipcraft/` changes, and `git diff` shows no removed line under `crates/`.

## Expected size

No test case is added and no locked case's assertions or name change: 0 cases, far under the caps of 24 and 40. 11 files that closed locks list are edited with setup lines only: 44 in fixture functions and 4 inside case functions (facts 5 and 6).

Product lines: 0 (0 at 1.44x). Test fixture lines: 48 added, none removed (about 69 at 1.44x). CI: 5 comment lines replaced by 6. Far under the 1,000-line split rule, so no split.
