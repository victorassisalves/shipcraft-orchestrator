# Item 007: `orq run` slice 3, the GREEN and the lock-closed fact (0.1 Pilot)

Status: proposal by Claude for the RED, revised after three reviews (contract, testability, interface). From the spec "item pipeline (0.1)", the spec "command line (0.1)", the roadmap's walking skeleton, item 004's `docs/agents/README.md` and samples, item 006, ADR-002, ADR-003, ADR-004 and ADR-009. Item 006 is merged on main (PR #11, 8af99b7); this item branches from there.

Item 006 sent four things here: the GREEN session, the lock-closed fact, the mechanical lane and Ctrl-C forwarding. This item takes the first two. The mechanical lane and Ctrl-C get their own items (choices 15 and 16). The plan's later items shift again: item 008 is Ctrl-C forwarding, item 009 is `shipcraft pr` (the PR slice), and item 010 is the mechanical lane. Ctrl-C comes before the PR slice because the PR slice adds the longest waits (CI and review rounds), and a Ctrl-C that orphans an agent should be fixed before orq waits that long.

## Discovery card

- Problem: `orq run` stops at green after the RED commit. The user still starts the GREEN by hand, writes its prompt, and reads `git log` and `shipcraft status` to know whether the lock closed. Nothing in orq knows a GREEN commit or a closed lock.
- Success signal: in a temporary git repository with fake `shipcraft`, `codex` and `claude`, `orq run <project> 002` goes from `main` through the RED commit to a GREEN commit whose lock is closed, and stops at pr with exit 0 and a `next` line naming `shipcraft pr`. A claude GREEN that committed is only read. A codex GREEN that left files and exited 0 gets orq's commit. A GREEN that changed nothing, kept the lock open or left a partial state is refused in three lines, after its final message. Nobody types a role, a prompt or a git command.
- Out of this item: the mechanical lane (item 010; it stays refused as in item 006); Ctrl-C forwarding (item 008); `shipcraft pr`, CI, review and merge (item 009 and later); starting a repair RED when the GREEN reports a wrong test (AGENTS.md gives that to the session the user talks to); worktrees; the journal and resume; a `--base` flag; the full context pack of spec-03; removing `GIT_*` or the host's variables from agent sessions; `orq status`, `pending`, `answer`, `report` and `doctor`.
- Process for this item's own RED: as in item 006, the Codex RED sandbox denies writes under `.git` and denies `/bin/ps`, so the RED session writes the tests, fixtures and stubs and stops. The session the user talks to runs `shipcraft red` and the commit outside the sandbox, as AGENTS.md's handover steps say.

## Measured for this item

Facts 1 to 6 were checked on 2026-12-05 with Shipcraft 2.97.0 and git 2.54.0, in a throwaway clone of this repository at 8af99b7 under the session's scratch folder, with this repository's `commit-msg` and `post-commit` hooks copied in. The clone was deleted afterwards. Nothing ran in the real checkout.

1. A new RED may change a test file of a closed lock. `crates/orq-cli/tests/run_red.rs` (listed in the closed locks d92d5d5a07f1, d1ae7c141611 and d8e2d0dceea1) was edited in place so its two success cases fail. `shipcraft red` exited 0 and printed `shipcraft: RED locked at .shipcraft/locks/8ecce624af3a.json: 86 file(s), 157 case(s), 2 failing: orq-cli::run_red::claude_commit_is_observed_without_red_or_extra_commit, orq-cli::run_red::codex_files_are_locked_and_committed_then_stop_at_green`. The commit hook accepted the RED commit: `shipcraft: RED commit checked: lock .shipcraft/locks/8ecce624af3a.json is committed open.` Renaming or dropping a case of a closed lock was not tried, so this item keeps every case name (choice 14).
2. A GREEN commit whose locked cases still fail is not refused. `git commit` exited 0, the commit stayed, and the hook printed `shipcraft: locked cases still fail; lock .shipcraft/locks/8ecce624af3a.json stays open.` on stderr. `shipcraft status` still listed the lock open. So "committed, lock still open" is the normal failing path of a GREEN, not an edge case. This corrects the plan's assumption that the hook refuses such a commit.
3. A GREEN commit that changes a locked test is refused with exit 1, nothing committed, and exactly three lines on stderr:
   ```text
   shipcraft refused: locked test crates/orq-cli/tests/run_red.rs changed after RED (in the index)
   Why: RED is the contract: GREEN changes the code, not the test that judges it
   Next: undo the change in crates/orq-cli/tests/run_red.rs; if the test looks wrong, stop and tell the RED author
   ```
4. A GREEN commit that makes the locked cases pass, with the message `feat: GREEN for item 999`, exited 0. The hook printed `shipcraft: all locked cases pass; .shipcraft/locks/8ecce624af3a.json close(s) right after this commit.` and `shipcraft: lock .shipcraft/locks/8ecce624af3a.json closed in commit b867de3.` The post-commit hook (`shipcraft close`) added `chore(shipcraft): close lock 8ecce624af3a` on top, inside the same `git commit` run. Afterwards HEAD was the close commit, the tree was clean, the lock file in HEAD had `"state": "closed"`, and `shipcraft status` printed `shipcraft: open locks: none`. In that run two `orq-core::run_red` cases failed (the edit changed a line they check), both listed in that lock, and the lock still closed. The hook printed "all locked cases pass" all the same: a closed lock means the cases the RED locked as failing now pass, not that the suite passes.
5. With no open lock, the hook allows any commit without running the suite: `shipcraft: no open lock; commit allowed.`, also for a commit that changes a test file of a closed lock.
6. Shipcraft 2.97.0 writes two briefs, `.shipcraft/briefs/red.md` and `.shipcraft/briefs/green.md` (the strings of its binary name no other brief).

Facts 7 and 8 were checked the same day in a tiny repository made with `shipcraft init --lang other` (a shell suite, no remote, no clone of this repository) under the scratch folder, then deleted.

7. A lock's closure cannot be faked by editing it. With an open lock whose `"state"` was set to `"closed"` by hand, `shipcraft status` still printed `open locks: <that lock>`. After that edit was committed with `--no-verify`, the post-commit hook printed that the commit `would be refused by CI (lock-edited)`, and status still listed the lock open. The contract reviewer also measured, in a clone of this repository, that a lock replaced by `{}` or by text that is not JSON stays listed open, and that a deleted lock is not listed (the `is_committed` check of choice 7 catches that one). The post-commit hook closes only the lock the commit-msg check marked (its own comment). A lock whose `state` and `seal` are both forged was not tried.
8. `shipcraft ci --base main` (no `--pr`, the local CI layer, in that tiny repository) accepts a branch that changes a test file of a closed lock. A branch whose new RED changed `tests/a.t` (listed in a closed lock on `main`), followed by its GREEN, gave `shipcraft: CI ok.` and exit 0. A branch that changed the same file with no RED also gave `CI ok.` and exit 0. So Shipcraft's own CI check does not refuse the in-place change of choice 14. This repository's checks on the PR (GitHub CI and `shipcraft pr`) were not run on such a change; the PR records them.

Also known before this item: item 006's live run of `orq run` with a codex RED on a throwaway clone went branch, codex RED (exit 0, sandboxed, no commit), `shipcraft red`, commit `test: RED for item 900` accepted by the hook, stop at green, in 74 s. A `claude -p --permission-mode auto` GREEN commits by itself and the hook closes the lock in a follow-up commit (item 004; this repository's 01a8b16, ee7c2af, c269bad and 99b5ed6, each a close commit that changes only `.shipcraft/locks/<id>.json`). A codex GREEN in its `workspace-write` sandbox cannot commit (item 004). `shipcraft status` lists open locks only.

## Choices this item makes where the spec is silent

Each is the plainest reading. Change the item before the RED if one is wrong.

1. A new core function, `run_green`, runs the whole slice: item 006's RED steps, then the GREEN. It is named for where it stops, as `run_red` is. `run_red` and `RunPorts` do not change, and `run_red`'s locked cases keep passing. `orq run` (no `--dry-run`) calls `run_green` instead of `run_red`; after this item only tests call `run_red`. Reason: `RedRun` holds no green role, root, base or brief, so a `run_green(red_run, ..)` that starts after `run_red` would read the roles, the root and the briefs again. And the entry point must not compose two core calls or filter their lines (`docs/architecture.md`: "An entry point adds no behavior").
2. `run_green` runs `dry_run` once. Its RED part is item 006's steps 2 to 18, with the same checks, refusals and progress lines, up to and including `orq: red committed: lock <lock>`. It does not print `run_red`'s last two lines (`stopped at green` and its `next`). How `run_green` and `run_red` share code is the GREEN's choice.
3. The GREEN brief is read before any change, right after the RED brief, through the existing `ShipcraftBriefs::brief(Phase::Green)`. A missing one is refused before the branch, as item 006 refuses a missing RED brief: the prompt starts with the brief, and orq invents no brief text.
4. The GREEN session gets `PhasePrompt::new(Phase::Green, <green brief>, <item>, <path>).to_string()`, the `[roles] green` role, `Phase::Green`, permission `Auto`, the checkout's top folder, and the same timeout as the RED. The command line passes 60 minutes for each session (item 006 choice 11). Item 004 measured a GREEN of a two-case item in 20 s; a GREEN that builds and runs a Rust workspace takes minutes, so 60 minutes leaves room. A later item may read it from configuration.
5. A new port reads the commit history: `VcsHistory`, with `head()` (HEAD's full commit id), `contains(commit)` (whether `commit` is HEAD or one of its ancestors) and `changed_by_head()` (the paths HEAD's own commit changed). Reason: after the RED commit, `changed_since(base)` is never empty and a GREEN that only fills stubs leaves the same path list, so no `VcsRead` method can tell "the GREEN committed" from "the GREEN did nothing", or tell the close commit from a commit after it. orq reads HEAD right after the RED fact (`red`) and again after the session. `VcsRead` and `VcsWrite` gain no method; `orq-adapter-git` implements the new trait.
6. What happens after the GREEN session is decided by facts, never by what the session said. First, the branch checked out must still be the item's branch. Then `head` is read; when it differs from `red`, `contains(red)` must be true (otherwise the session rewrote the branch). Then `dirty` (`changed_paths`) is read, and one table decides. `moved` is `head != red`.

    | `moved` | `dirty` | What orq does |
    |---|---|---|
    | no | empty | (c) refused: the GREEN changed nothing |
    | no | not empty | (b) a sandboxed GREEN (codex): stage every change, commit, then the GREEN fact |
    | yes | empty | (a) a GREEN that committed itself (claude): the GREEN fact, nothing staged |
    | yes | not empty | refused: a partial GREEN, nothing staged and `shipcraft status` not run |

    Row (b) needs a session that exited 0 and did not time out. Otherwise it is refused with nothing staged: the green brief tells a GREEN that finds a wrong test to stop and report it, and a session that timed out or failed may have stopped mid-edit. orq commits a GREEN's files only when the session ended normally. Rows (a) and (c) and the partial row do not depend on the exit.
    Then, still before row (b) stages anything, a lock path (item 006's form, `.shipcraft/locks/<name>.json`) in `dirty` is refused as `orq refused: the green session changed <path>, which orq never commits`: a GREEN never writes a lock (AGENTS.md, ADR-009), and only the hook closes one. A changed locked test is not checked by orq: the hook refuses that commit (fact 3) and the refusal passes through.
    Reason for the partial row: orq cannot tell which leftovers belong with the session's own commits, and a commit of leftovers after the hook closed the lock would land with no lock to judge it (fact 5).
7. The lock-closed fact, the same check in rows (a) and (b), in this order:
    - After orq's own commit only, `dirty` read again must be empty.
    - The RED's lock (`lock`, the one the RED fact found) must be a file in HEAD's tree (`is_committed`). This stops a session that deleted the lock from passing as closed.
    - `shipcraft status` must list no open lock. A listing that holds `lock` is refused as "still open after the green commit" (fact 2: the hook keeps it open while a locked case fails). A listing of other locks only is refused as "open locks after the green commit".
    - HEAD's own commit must have changed `lock` (`changed_by_head`). The hook closes a lock in a commit of its own that changes only the lock (fact 4; 01a8b16, ee7c2af, c269bad, 99b5ed6), so HEAD must be that close commit. A commit after it was judged by no lock (fact 5), so it is refused, even a harmless one; the user opens the PR by hand then.
    orq parses no lock JSON (item 006 choice 13, ADR-003). Status is the judge of "open": with a clean tree it reads HEAD's own lock files, a lock edited by hand stays listed open (fact 7), and a committed lock that status does not list is closed. "HEAD moved past the RED commit" is part of the table, not of the fact. The status check comes before the `changed_by_head` check so that a lock still open after orq's commit (HEAD is then orq's commit, which does not change the lock) is refused as "still open", not as a later commit.
8. Row (b)'s commit message is `feat: GREEN for item <id>`, deterministic, beside the RED's `test: RED for item <id>`. The hook accepted it (fact 4). The real GREEN commits of this repository use `feat(<scope>): …` and `fix(<scope>): …`; orq knows no scope, and the repository merges by squash, so main's message comes from the PR title, not from this commit. orq runs `git commit -m <message>` with the hooks, never `--no-verify`. orq never runs `shipcraft close`: the post-commit hook closes the lock, and orq only reads whether it did.
9. The GREEN's final message is shown when the GREEN step refuses, never on success. Every refusal after the `orq: green ended` line is preceded on stdout by `orq: green final message:` and then one line `orq: > <line>` for each line of `SessionEnd::final_message()`. The lines are the message's `str::lines()`. Each line drops every control character except tab (a lone `\r` or an escape sequence cannot overwrite the `orq: > ` prefix on a terminal and forge an `orq:` line). A line that is then empty prints as `orq: >`, with no trailing space. With no final message, nothing is printed. `SessionEnd::with_final_message` already drops trailing whitespace and turns an empty or blank message into none, so a message never ends in an empty line. Reason: a GREEN that finds a locked test wrong stops and reports it (the GREEN brief), and AGENTS.md's repair needs that report; a refusal's three lines cannot hold it (`Refusal::new` makes each part one line), and every stdout line starts with `orq: `. `SessionEnd::error()` is not shown (see Limits).
10. A GREEN that changed nothing is refused with its own Next line, not item 006's recovery line, since there are no files to set aside. With a final message: `Next: read the green session's final message above; if it reports a wrong test, repair it as AGENTS.md says, otherwise start the GREEN again by hand on <branch>`. With no final message (a timeout, an output orq could not read, an agent error): `Next: the green session left no final message; start the GREEN again by hand on <branch> with the [roles] green agent`. orq starts no repair session.
11. Every other refusal orq writes itself after the branch exists keeps item 006 choice 17's Next line (`set aside the session's files (git stash push --include-untracked), then git switch <base> && git branch -D <branch> to start over (this drops any commit on <branch>), or finish the item by hand on <branch>`), with one exception. A lock still open after orq's own commit (row b) gets: `Next: HEAD is orq's commit feat: GREEN for item <id> with the green session's files; if the session reported a wrong test, undo that commit with git reset --soft HEAD~1 and repair the test as AGENTS.md says, otherwise fix the code on <branch> and commit again`. Reason: AGENTS.md's repair sets the GREEN's work aside, and it cannot once a GREEN commit exists; with the lock still open no close commit was made, so `HEAD~1` is the RED commit and the soft reset gives the files back. Shipcraft refusals (from the hook on `git commit`) and `Err(Refused(..))` from the agent runner pass through verbatim. Port errors follow item 006 choice 17.
12. Facts: `run_green` keeps an `Item::tracked(Lane::Behavior, Caps { ci: 2, review: 2 })`, applies `Started`, `SpecReady` and `RedCommitted` as `run_red` does, and `GreenCommitted` after the lock-closed fact; the state is pr. The `Item` stays inside `run_green` until the journal item; no test observes it.
13. The stop at pr: exit 0, the line `orq: green committed: lock <lock> closed`, then `orq: stopped at pr: orq run opens the PR in a later version`, then `orq: next: run shipcraft pr on <branch> to open the PR`. Criteria 13 and 14 lock what the binary prints when it stops at pr, and item 009 changes that stop by design: its intent says so, and its RED changes those two cases in place, keeping their names (facts 1 and 8 show Shipcraft allows it). Every `orq-core` case of this item stays valid: item 009 adds its own function and its own ports value (for example `PrPorts::new(&GreenPorts, ..)`) beside `run_green`, which stays frozen, as this item does beside `run_red`.
14. Existing tests. `orq run` now continues past the RED, so two locked cases of item 006 observe a different end, and this item's intent says so (AGENTS.md: existing tests are not contradicted "unless the change says that behavior changes"; item 006 choice 24 announced it). Read from `crates/orq-cli/tests/run_red.rs`:
    - AC 26, `codex_files_are_locked_and_committed_then_stop_at_green`: its fake `claude` is not the case's agent, so it records its call and exits 97 with nothing on stdout. As the GREEN it changes nothing. Its stdout is not a claude result, so the adapter sets an error and no final message. `orq run` now exits 1 with the refusal of row (c), with no final message lines. The case's exact stdout, its exit code 0, its empty stderr and its "claude never ran" check (`claude.calls` must not exist) all break. Its RED checks still hold: the branch, one commit over `main`, `test: RED for item 002`, the tree, the lock's bytes, the clean tree, and `shipcraft.calls` = `status`, `red`, `status` (row (c) reads no status).
    - AC 27, `claude_commit_is_observed_without_red_or_extra_commit`: both roles are claude. The fake's second call (as the GREEN) rewrites the same RED file and lock with the same bytes, `git commit` finds nothing to commit, and the fake exits 97 before it prints its JSON. Same breaks and same holds as AC 26, with `shipcraft.calls` = `status`, `status`.
    - AC 28 (dirty tree, usage) and `run_red_outside.rs` (AC 30) refuse before either brief is read and stay valid. `run_dry_run.rs`, `short_flags.rs` and every `orq-core` case of item 006 stay valid (`run_red` is unchanged).
    So this item's RED changes AC 26 and AC 27 in place, keeping their names (fact 1 measured an in-place change; a rename was not tried), as criterion 15 says. Their names still say "then_stop_at_green" and their shared `success` helper now asserts exit 1; that mismatch is accepted. Their shared `prepare` also writes `brief-green.md` as `.shipcraft/briefs/green.md` into the baseline commit, since `run_green` refuses a missing GREEN brief before the branch (choice 3); AC 28, which uses `prepare` too, is not affected. No other locked file changes. The new success paths go in new files. The changed cases count toward the cap.
    An alternative keeps AC 26 and AC 27 unchanged: stop at green, with item 006's lines and exit 0, when `.shipcraft/briefs/green.md` is missing (their `prepare` writes no green brief). It is not taken. It needs a two-way return type (stopped at green or at pr), it runs a RED whose GREEN cannot be started with a brief, and every Shipcraft 2.97 project has the brief (fact 6). Changing the two cases in place is allowed by the hook (fact 1) and by CI (fact 8).
15. The mechanical lane stays refused, with item 006's refusal unchanged, and moves to item 010. Reasons: Shipcraft writes no brief for it (fact 6), the GREEN brief tells the session to start from a RED commit and make locked tests pass, and orq invents no brief text, so the mechanical prompt needs its own decision; and with no open lock the hook allows any commit without running the suite (fact 5), so nothing would judge AGENTS.md's "once the tests it affects pass in one run" without a further decision (for example `shipcraft ci --base <base>`, which fact 8 shows runs the suite locally). Budget was not the reason. `Item::tracked` already moves a mechanical item `Queued -Started-> Green -GreenCommitted-> Pr`, so item 010 needs no state change.
16. Ctrl-C forwarding moves to item 008, right after this one and before the PR slice. Reasons: std has no signal API and `unsafe_code` is forbidden, so it needs a crate (`ctrlc` or `signal-hook`) in the command line or an adapter; the agent runner runs its child inside `run`, so a handler on another thread needs a way to reach the running group (a shared handle in `orq-adapter-agent`) and the core a new "interrupted" outcome; and its test sends SIGINT to a child `orq` while a fake agent sleeps, which needs its own timing rules. Until then, Ctrl-C on `orq` still does not reach the session's process group.
17. Ports: `run_green` takes a `GreenPorts` value built from a `RunPorts` and a `VcsHistory` (two references), so `RunPorts` never grows and every constructor stays under clippy's limit of seven. New port methods come only as new traits. The GREEN's commit message and its handover table live in the core; git syntax stays in `orq-adapter-git`; Shipcraft's text stays in `orq-adapter-shipcraft` (unchanged in this item).
18. Types that will grow (`GreenPorts`, `GreenRun`) have private fields, a constructor where needed and accessors. `VcsHistory` never gains a required method.

## Behavior

### `run_green` (`orq-core`)

`run_green(project, item, base, timeout, &ports, progress)` runs these steps in order. The first refusal ends the run and returns `Err`. "Item 006 step N" means that step of `run_red` under item 006's Behavior, with the same calls, refusals and progress lines.

1. Item 006 steps 1 to 10, calling `dry_run` once. The mechanical lane is refused by step 2's refusal, unchanged.
2. `briefs.brief(Phase::Green)`: `Ok(None)` is refused with `orq refused: no GREEN brief (.shipcraft/briefs/green.md)`; an error as in item 006 choice 17, before the branch.
3. Item 006 steps 11 to 18: the branch, the RED session, its handover and the RED fact. Apply `RedCommitted`, then progress `orq: red committed: lock <lock>`. `run_red`'s `stopped at green` and `next` lines are not printed.
4. `red = history.head()`. Its error is refused as in choice 11.
5. Progress `orq: green started: <green role>` (the role as `Role` prints it). `agents.run(request)` with the role `plan.green()`, `Phase::Green`, the root from item 006 step 4, the prompt `PhasePrompt::new(Phase::Green, <green brief>, item, path).to_string()` and `timeout`. `Err` (no process started) is refused as in choice 11, with no further step and no `green ended` line.
6. Progress `orq: green ended: <how>`, with item 006's `<how>` (`exit <code>`, `ended by a signal`, `timed out after <seconds> s`). From here on, every refusal is preceded by the final message lines of choice 9.
7. `vcs.current_branch()` must be the item's branch; otherwise `orq refused: the green session left <branch>: <current> is checked out`.
8. `head = history.head()`. When `head != red`, `history.contains(red)` must be true; otherwise `orq refused: the green session rewrote <branch>: the RED commit <red> is no longer on it`.
9. `dirty = vcs.changed_paths()`, then the table of choice 6:
    - (c): `orq refused: the green session changed nothing (<agent>, <how>)`, `Why: no commit after the RED commit and no change in the working tree; a GREEN that finds a locked test wrong stops and reports it`, and a Next line of choice 10.
    - Partial: `orq refused: the green session left a partial GREEN (<agent>, <how>)`.
    - Row (b), first: a session that did not exit 0, or timed out, gives `orq refused: the green session left changes and no commit (<agent>, <how>)` and `Why: orq commits a GREEN's files only after a session that exited 0 within its time`.
    - Row (b), then: the first lock path in `dirty`, in order, gives `orq refused: the green session changed <path>, which orq never commits`.
10. Row (b): `vcs_write.stage_all()`, then `vcs_write.commit("feat: GREEN for item <id>")`, then progress `orq: commit: feat: GREEN for item <id>`. A hook's Shipcraft refusal is returned verbatim; a `Failed` gives `orq refused: git commit failed`.
11. The lock-closed fact (choice 7), in rows (a) and (b):
    - After orq's commit only: `vcs.changed_paths()` must be empty, otherwise `orq refused: the working tree has changes after the GREEN commit`.
    - `vcs.is_committed(lock)` must be true, otherwise `orq refused: lock <lock> is not committed on <branch>` (and `status()` is not run).
    - `shipcraft.status()`: open locks that include `lock` give `orq refused: lock <lock> is still open after the green commit`, with `Why: Shipcraft's commit hook keeps a lock open while one of its locked cases fails` (and, in row (b), the Next line of choice 11's exception); other open locks give `orq refused: open locks after the green commit: <paths joined by ", ">`, in status's order.
    - `history.changed_by_head()` must hold `lock`, otherwise `orq refused: HEAD on <branch> is not the commit that closed lock <lock>`, with `Why: Shipcraft's hook judges no commit made after a lock closes`.
12. Apply `GreenCommitted`; the state is pr. Progress `orq: green committed: lock <lock> closed`, `orq: stopped at pr: orq run opens the PR in a later version`, `orq: next: run shipcraft pr on <branch> to open the PR`. Return `Ok(GreenRun)`.

The progress lines of a codex RED that left files and no lock (item 006's case c) and a claude GREEN that committed itself (row a), with the repository's roles, in order:

```text
orq: item <id>: <title>
orq: branch item/<id>-<slug> created from main
orq: red started: codex (gpt-6.1-sol, effort medium)
orq: red ended: exit 0
orq: shipcraft red: locked .shipcraft/locks/66a3beb6a1da.json
orq: commit: test: RED for item <id>
orq: red committed: lock .shipcraft/locks/66a3beb6a1da.json
orq: green started: claude
orq: green ended: exit 0
orq: green committed: lock .shipcraft/locks/66a3beb6a1da.json closed
orq: stopped at pr: orq run opens the PR in a later version
orq: next: run shipcraft pr on item/<id>-<slug> to open the PR
```

Row (b) adds `orq: commit: feat: GREEN for item <id>` between the `green ended` line and the `green committed` line. The RED part varies as in item 006 (its cases a, b and c). These lines are checked as an exact list: no other line comes between them.

The `shipcraft status` calls of a successful run are three: `dry_run`, the RED fact, the lock-closed fact. A successful run calls `head` twice (after the RED fact and after the session) and `changed_by_head` once (last).

### The ports' adapters

- `GitCli` (existing crate) implements `VcsHistory`, with the same environment, working directory and standard input as its other commands (item 006 choice 20):
  - `head`: `git rev-parse --verify HEAD^{commit}`, its output with the trailing newline removed. A repository with no commit is `Failed { what: "git rev-parse", .. }`.
  - `contains(commit)`: a `commit` that `Sha::parse` refuses (not 40 or 64 hex digits) is `Ok(false)` without running git, so no argument can start with `-`. Otherwise `git merge-base --is-ancestor <commit> HEAD`: exit 0 is true, exit 1 is false, any other exit is `Failed { what: "git merge-base", detail }` with the exit code and the last line of stderr that is not blank (git 2.54.0 exits 128 for a well-formed id that is no commit).
  - `changed_by_head`: `git diff-tree --root --no-commit-id --name-only -r -z --no-renames HEAD`, split on NUL, empty parts dropped, in git's order. `--root` makes the first commit list its files. A nonzero exit is `Failed { what: "git diff-tree", detail }` as above.
  - A program that cannot be found is `Missing { program }`, as for the other commands.
- `ShipcraftCli` does not change; `brief(Phase::Green)` already reads `.shipcraft/briefs/green.md` (item 006, whose criterion 17 covers the missing case).
- `AgentCli` does not change.

### The command line

- `orq run <project> <item>` builds the same adapters as item 006, calls `run_green` with the base `main` and a timeout of 60 minutes for each session, prints each progress line on stdout as it comes, and exits 0 on `Ok`. On `Err` it prints the refusal on stderr and exits 1.
- `--dry-run`, `--version`, the usage errors and the usage line do not change.

### Limits and open points for later items (not tested here)

- Live check after the GREEN, by hand, recorded in the PR: a full `orq run` on a throwaway clone with a throwaway item, the real codex RED and the real claude GREEN, to the stop at pr. The PR records the progress lines, each session's duration, `git log --format='%h %s' main..HEAD` (expected: the RED commit, the GREEN's own commit or commits, `chore(shipcraft): close lock <id>`), and `shipcraft status`'s open locks line. It also re-checks item 006's open live point: while codex runs a command, `ps -o pid,ppid,pgid,sess` shows whether its children stay in the session's process group.
- A codex GREEN was not run live. In its sandbox it cannot commit (item 004) and its test runs may fail where `/bin/ps` is denied; orq commits what it leaves and the hook judges it. Whether a codex GREEN is useful is a role choice in `.shipcraft.toml`, not orq's.
- A codex GREEN that reports a wrong test but exits 0 and leaves files is still committed by orq (row b). If the lock stays open, choice 11's exception gives the way back (`git reset --soft HEAD~1`, then AGENTS.md's repair). If the leftovers happen to close the lock, the run succeeds; the final message is not shown on success.
- An unknown `[roles] green` agent (for example `gemini`) or a prompt the runner refuses is found only when the GREEN starts, after the RED commit. `dry_run` does not check the agent name. A later item checks the roles before the branch.
- A closed lock means its locked cases pass, not that the suite passes (fact 4). CI judges the suite once, as AGENTS.md says; that is the PR item's concern.
- A GREEN that leaves its lock open (fact 2) leaves its commits on the branch. With no resume, the Next lines of choice 11 give the commands to start again by hand or start over. A new GREEN started by hand on that branch is the user's call.
- A GREEN that commits again after the hook's close commit is refused by the last check of choice 7, even when the extra commit is harmless (for example a note). The user checks it and opens the PR by hand.
- If the post-commit hook fails to close the lock after passing cases, orq refuses with "still open"; `shipcraft close` by hand may close it. orq never runs it.
- A GREEN that forges both a lock's `state` and its `seal`, or runs `shipcraft close`, `shipcraft red --redo` or `--replace` itself, was not measured. A lock edited by hand stays open for status (fact 7), and a deleted lock fails `is_committed`.
- The wrong-test repair (stash the GREEN's work, a new RED with `shipcraft red --redo`, restore) is not run by orq. Choice 10's refusal points to AGENTS.md.
- Only the final message is shown, not `SessionEnd::error()` (for example an unknown model). The refusal's first line names the agent and how it ended. The journal item may show more.
- `head()` returns text. Item 009 parses it with `Sha::parse` where it needs a `Sha` (for `Report::Head`), and refuses a head that does not parse.
- Ignored files the GREEN writes are not staged in row (b) (item 006's limit).
- orq captures the hook's output on `git commit`, which runs the locked cases: nothing is shown for minutes, and the commit has no timeout.
- Item 006's limits on `GIT_*` in agent sessions, codex helper processes outside the session's group after a timeout, the base fixed to `main`, and the tests' use of the system git config still hold.
- Ctrl-C on `orq` does not reach the session's process group (item 008).
- `run_red` stays public and tested, but the binary no longer calls it. Removing it needs an item that says so.

### Samples the fakes replay

- Live: `crates/orq-cli/tests/fixtures/lock-open.json` (item 006, unchanged). New: `lock-closed.json`, a copy of main's `.shipcraft/locks/079897403557.json` (format 5, `"state": "closed"`; the same bytes as at 01a8b16, where the hook closed it), into `crates/orq-cli/tests/fixtures/`. The fakes write it over `.shipcraft/locks/66a3beb6a1da.json` to play the hook's close. orq never reads its content.
- Live: `.shipcraft/briefs/green.md` (Shipcraft 2.95.0), copied as `brief-green.md` into `crates/orq-cli/tests/fixtures/`. `crates/orq-core/tests/fixtures/brief-green.md` already holds the same bytes (item 005) and is reused.
- Live, reused unchanged: `status.txt`, `status-open-lock.txt`, `claude-green-result.json`, `codex-red-events.jsonl`, `codex-red-last-message.txt`, `refusal.txt`, `item-002-rounds-and-sha.md`, `shipcraft.toml` and `brief-red.md` of `crates/orq-cli/tests/fixtures/`. `claude-green-result.json` is a real GREEN's output: its `result` says the GREEN committed and the lock closed, which is what the "changed nothing" case shows orq does not believe.
- Live, quoted under "Measured for this item": the hook's three outputs (refusal of a locked test change, "stays open", "closed in commit"). orq reads none of them; the refusal has the three-line form item 006 assumed.

## Frozen interface

Additions only. Everything items 001 to 006 froze stays as it is, `run_red` and `RunPorts` included.

Crate `orq-core`, exported at the crate root, still with no dependency:

```rust
use std::time::Duration;

/// Port: what orq reads of the commit history. Never gains a required method.
pub trait VcsHistory {
    /// HEAD's full commit id.
    fn head(&self) -> Result<String, ToolError>;
    /// Whether `commit`, a full commit id (40 or 64 hex digits, as `head` returns),
    /// is HEAD or one of its ancestors. Anything else is `Ok(false)`.
    fn contains(&self, commit: &str) -> Result<bool, ToolError>;
    /// The paths HEAD's own commit changed against its parent (all its files for a
    /// first commit). A merge at HEAD is not covered.
    fn changed_by_head(&self) -> Result<Vec<String>, ToolError>;
}

/// The ports `run_green` uses: `run_red`'s ports and the history. Never grows.
pub struct GreenPorts<'a> { /* private fields */ }
impl<'a> GreenPorts<'a> {
    pub fn new(run: &'a RunPorts<'a>, history: &'a dyn VcsHistory) -> GreenPorts<'a>;
}

/// Where `run_green` stopped: state pr, after the GREEN commit, with the RED's lock closed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GreenRun { /* private fields */ }
impl GreenRun {
    pub fn item(&self) -> &ItemSpec;
    /// "item/<id>-<slug>".
    pub fn branch(&self) -> &str;
    /// The RED's lock, now closed, as `shipcraft status` printed it when it was open.
    pub fn lock(&self) -> &str;
}

/// `orq run` without `--dry-run`: the RED, then the GREEN, up to the closed lock,
/// in the order under Behavior. `timeout` applies to each session.
/// `progress` gets each progress line, without a newline, as it happens.
pub fn run_green(
    project: &str,
    item: &str,
    base: &str,
    timeout: Duration,
    ports: &GreenPorts<'_>,
    progress: &mut dyn FnMut(&str),
) -> Result<GreenRun, Refusal>;
```

Crate `orq-adapter-git` (no new dependency):

```rust
impl orq_core::VcsHistory for GitCli {}
```

`orq-cli`'s interface does not change: `orq run <project> <item> [--dry-run]` and `orq --version`, with the usage line `orq: usage: orq run <project> <item> [--dry-run] | orq --version`, and the output and exit codes under Behavior.

No blueprint change, no new crate and no new external dependency. The PR names ADR-003 and ADR-004.

Tests live in new files: `crates/orq-core/tests/run_green.rs` (in-memory fakes, no process), `crates/orq-adapter-git/tests/git_history.rs` (real temporary repositories), and `crates/orq-cli/tests/run_green.rs` (the `orq` binary with a real temporary repository and fakes). The one locked file this item changes is `crates/orq-cli/tests/run_red.rs`, for criterion 15 only. Fixtures go under each crate's `tests/fixtures/`, inside `test_globs`. No test runs a real codex, claude or Shipcraft, or a network.

How the temporary repositories and the fakes are built: exactly item 006's section of that name, with these additions. A case that breaks it is a wrong test, whatever it asserts.

- The new process test files reuse item 006's locked helper through `#[allow(dead_code)] #[path = "fixtures/run_support.rs"] mod support;` (`crates/orq-cli/tests/fixtures/run_support.rs` and `crates/orq-adapter-git/tests/fixtures/run_support.rs`), unchanged, exactly as `run_red.rs` does (CI runs clippy with `-D warnings` on all targets). Every `git` a test starts goes through its `git_at`; every process through its `clean_command`; every fake through its `script` (which adds the `pwd -P` check); the child's `PATH` is its `child_path()`. No test edits a helper.
- Every new fake of `crates/orq-cli/tests/run_green.rs` that runs `git` first checks `pwd -P` and then that `git rev-parse --show-toplevel` prints the canonical project, and exits 97 without writing when either differs. The fake agents get the `pwd -P` line through `script`; the fake post-commit hook is not written by `script` (it lives in `hooks/`, not `bin/`), so the test writes that file itself with the same `pwd -P` line first, the canonical project single-quoted as `quote` does. The kept fakes of `run_red.rs` (criterion 15) do not change.
- The fake `shipcraft` of `run_green.rs`: for `status`, it prints `status-open-lock.txt` when `.shipcraft/locks/66a3beb6a1da.json` exists and `/usr/bin/cmp -s` finds it equal to `lock-open.json`, and `status.txt` otherwise (a closed lock is not listed); for `red`, item 006's fake.
- The fake post-commit hook is written as `post-commit` (mode 755) into the test's `hooks` folder (the one `init_at` sets as `core.hooksPath`) after the baseline commit, in criterion 14 only. It does nothing (exit 0) unless HEAD's subject is exactly `feat: GREEN for item 002` and the lock equals `lock-open.json` (`/usr/bin/cmp -s`). Then it copies `lock-closed.json` over the lock, runs `git add -- .shipcraft/locks/66a3beb6a1da.json` and `git commit -q -m 'chore(shipcraft): close lock 66a3beb6a1da'`, never `--no-verify`. The nested commit runs the hook again, which then finds a different subject and does nothing. It reads nothing from standard input.
- A fake GREEN tells itself from a RED by its prompt: a codex fake tests `case "$*" in *'You are the GREEN session.'*)` before its `-o` loop (which shifts the arguments away), and acts as the GREEN when it matches. The RED prompt and `brief-red.md` do not hold that text; `green.md` holds `You are the GREEN session:` with a colon, so the match comes from `PhasePrompt`'s first line.
- Every command-line case installs all three fakes. A fake the case does not expect records its call and exits 97.
- Besides item 006's argument record (`<name>.calls`), each fake agent of `run_green.rs` appends one line `run` to `<name>.runs` in the test's folder at each call, so a case can count the runs (a prompt spans many lines of `.calls`).

## Acceptance criteria (countable)

In `orq-core` (`crates/orq-core/tests/run_green.rs`), with in-memory fakes of the eight ports (`RunPorts`'s seven and `VcsHistory`) that record every call in order, a fake root `/work/project`, the roles of the repository's `.shipcraft.toml` (red `codex (gpt-6.1-sol, effort medium)`, green `claude`), a behavior item `002` with path `docs/items/item-002-rounds-and-sha.md`, the brief texts `brief-red.md` and `brief-green.md`, and a 3 s timeout. Where a criterion lists what a fake returns, the fake returns those values in that order, one per call. Unless a criterion says otherwise, the RED part is item 006's case (c): `current_branch` returns `main`, then the item's branch twice; `changed_paths` returns `[]`, then `[crates/x/tests/a.rs]`, then `[]` (after the RED commit); `changed_since` returns `[]`, then `[.shipcraft/locks/66a3beb6a1da.json, crates/x/tests/a.rs]`; `status` returns no open lock, then that lock open; `is_committed` is true for the item path and for the lock; `red()` returns the lock; both sessions exit 0 with no final message; `head` returns `R` = forty `a`s first; `changed_by_head` returns `[.shipcraft/locks/66a3beb6a1da.json]`. `H` is forty `b`s.

1. Row (a): after the GREEN, `head` returns `H`, `contains(R)` true, `changed_paths` `[]`, `is_committed(lock)` true, `status` no open lock, and `changed_by_head` the lock. `run_green(.., "main", 3 s, ..)` returns `GreenRun` with branch `item/002-rounds-and-sha` and that lock. Progress is exactly the twelve lines under Behavior. Both briefs were read before `create_branch`. `status()` was called exactly three times, `roles()` and `load` once each, `head` twice and `changed_by_head` once, after the third `status`. The second `run` request has the green role, `Phase::Green`, `/work/project`, the 3 s timeout and the prompt `PhasePrompt::new(Phase::Green, <green brief>, <item>, <path>).to_string()`. The first `head` call comes after the RED fact's `status` and before the second `run`. `stage_all` and `commit` were each called once (the RED's).
2. Row (b): after the GREEN, `head` returns `R`, then `changed_paths` returns `[src/lib.rs]`, then `[]`; `is_committed(lock)`, `status` and `changed_by_head` answer as in criterion 1. Progress holds `orq: commit: feat: GREEN for item 002` between `orq: green ended: exit 0` and the `green committed` line. `stage_all` was called twice and `commit` was called with `test: RED for item 002`, then `feat: GREEN for item 002`; `contains` was never called.
3. Before the branch: `brief(Phase::Green)` `Ok(None)` gives exactly `orq refused: no GREEN brief (.shipcraft/briefs/green.md)` as the first line, nothing on progress, no `create_branch` and no `run`. A mechanical item (with a green role) gives item 006's first line `orq refused: item 002 is on the mechanical lane, which orq run does not take yet`, nothing on progress, and no `VcsRead` call.
4. The GREEN session not started: the second `run` returning `Err(Missing { program: "claude" })` gives exactly `orq refused: claude is not installed or not on PATH`, `Why: orq run starts claude and could not find it` and choice 11's Next line for `main` and `item/002-rounds-and-sha`; progress ends with `orq: green started: claude`; no second `stage_all`. `Err(Refused(..))` of `refusal.txt` gives that refusal unchanged.
5. Row (c), facts over words: `head` returns `R` and `changed_paths` `[]`, with a session that exits 0 and has the final message built by `with_final_message("line one\r\n\nline\rthree\na\u{8}b\u{1b}[2Kc\td")`. The refusal is exactly `orq refused: the green session changed nothing (claude, exit 0)`, `Why: no commit after the RED commit and no change in the working tree; a GREEN that finds a locked test wrong stops and reports it`, `Next: read the green session's final message above; if it reports a wrong test, repair it as AGENTS.md says, otherwise start the GREEN again by hand on item/002-rounds-and-sha`. Progress ends with `orq: green ended: exit 0`, `orq: green final message:`, `orq: > line one`, `orq: >`, `orq: > linethree`, `orq: > ab[2Kc\td` (the backspace and the ESC dropped, the tab kept). With `SessionEnd::new(None, true)` and no final message: `(claude, timed out after 3 s)`, progress ending with `orq: green ended: timed out after 3 s`, no final message line, and the Next line exactly `Next: the green session left no final message; start the GREEN again by hand on item/002-rounds-and-sha with the [roles] green agent`. With `SessionEnd::new(None, false)`: `(claude, ended by a signal)`. No second `stage_all`, and `status()` called twice.
6. Refused before row (b) stages, each with no second `stage_all` or `commit` and `status()` called twice:
    - `head` `H`, `contains(R)` true and `changed_paths` `[src/lib.rs]` give `orq refused: the green session left a partial GREEN (claude, exit 0)` with choice 11's Next line.
    - `head` `R`, `changed_paths` `[src/lib.rs]` and a GREEN session that exits 1 give `orq refused: the green session left changes and no commit (claude, exit 1)`, `Why: orq commits a GREEN's files only after a session that exited 0 within its time`, and choice 11's Next line.
    - `head` `R` and `changed_paths` `[.shipcraft/locks/66a3beb6a1da.json, src/lib.rs]` give `orq refused: the green session changed .shipcraft/locks/66a3beb6a1da.json, which orq never commits`.
7. Lost states, each refused with no second `stage_all` or `commit`: `current_branch` after the GREEN returning `main` gives `orq refused: the green session left item/002-rounds-and-sha: main is checked out` and no `head` call after the session; `head` `H` with `contains(R)` false gives `orq refused: the green session rewrote item/002-rounds-and-sha: the RED commit <R> is no longer on it`; the first `head` (after the RED fact) returning `Failed { what: "git rev-parse", detail: "exit 128: boom" }` gives `orq refused: git rev-parse failed` with no second `run` and no `green started` line.
8. The lock-closed fact refused, each with no `green committed` line:
    - Row (a), `status` listing the lock open: `orq refused: lock .shipcraft/locks/66a3beb6a1da.json is still open after the green commit`, whose Why line is exactly `Why: Shipcraft's commit hook keeps a lock open while one of its locked cases fails`, with choice 11's Next line, and no `changed_by_head` call. With the final message `done`, progress holds `orq: green final message:` and `orq: > done` right after `orq: green ended: exit 0`.
    - Row (b) (`head` `R`, `changed_paths` `[src/lib.rs]` then `[]`), the same status after orq's commit (the measured failing path): the same first and Why lines, after the `orq: commit: feat: GREEN for item 002` line, and exactly the Next line of choice 11's exception: `Next: HEAD is orq's commit feat: GREEN for item 002 with the green session's files; if the session reported a wrong test, undo that commit with git reset --soft HEAD~1 and repair the test as AGENTS.md says, otherwise fix the code on item/002-rounds-and-sha and commit again`.
    - Row (a), `status` listing only `.shipcraft/locks/b.json`: `orq refused: open locks after the green commit: .shipcraft/locks/b.json`.
    - Row (a), `is_committed(lock)` false: `orq refused: lock .shipcraft/locks/66a3beb6a1da.json is not committed on item/002-rounds-and-sha`, and `status()` called only twice.
    - Row (b), `changed_paths` after orq's commit returning `[src/other.rs]`: `orq refused: the working tree has changes after the GREEN commit`, and `status()` called only twice.
    - Row (a), `status` no open lock and `changed_by_head` returning `[src/lib.rs]`: `orq refused: HEAD on item/002-rounds-and-sha is not the commit that closed lock .shipcraft/locks/66a3beb6a1da.json`, whose Why line is exactly `Why: Shipcraft's hook judges no commit made after a lock closes`, and `status()` called three times.
9. Row (b)'s commit: `commit` returning `Refused` of `refusal.txt` gives that refusal unchanged; `Failed { what: "git commit", detail: "exit 1: boom" }` gives `orq refused: git commit failed` and `Why: exit 1: boom`. In both, no `commit: feat` line and `status()` called twice.
9b. `run_green` keeps item 006's RED checks. For each sub-case, `run_green` and `run_red`, given fakes built the same way, return equal `Refusal`s, `run_green`'s progress holds no `orq: green started` line, and its agent runner was called at most once. The sub-cases: current branch `item/old` with base `main` (item 006 criterion 6); a plan with the open lock `.shipcraft/locks/a.json` (criterion 7); `branch_exists` true (criterion 6); the RED changed nothing: `committed` and `dirty` empty after a session with exit 0 (criterion 9); a partial RED: `committed` holding a test file and `dirty` another file (criterion 10); the red session left the branch: `current_branch` after the session returning `main` (criterion 10); after orq's commit in case (b), a status with no open lock, giving `no open lock committed on item/002-rounds-and-sha` (criterion 13).

In `orq-adapter-git` (`crates/orq-adapter-git/tests/git_history.rs`), on real temporary repositories built as item 006 says:

10. `head()` on a repository with one commit equals the test's `git rev-parse HEAD` output (40 hex digits); after a second commit it equals the new one. On a repository with no commit, `head()` gives `Failed { what: "git rev-parse", .. }`.
11. With `main` at commits `C1` then `C2`, and a branch `side` made from `C1` with one commit `S`, checked out on `main`: `contains(C1)` and `contains(C2)` are true and `contains(S)` is false; `contains("main")`, `contains("-x")` and `contains("")` are `Ok(false)`; a well-formed id of forty `0`s that is no commit gives `Failed { what: "git merge-base", .. }`.
12. `changed_by_head()` on a repository whose one commit holds `a.txt` and `b c.txt` is exactly `a.txt`, `b c.txt`. After a second commit that changes `a.txt` and adds `s/n 1.rs`, it is exactly `a.txt`, `s/n 1.rs`, with `b c.txt` absent.

The `orq` binary, with a real temporary repository and fakes on the child's `PATH`, each repository's one commit holding the live `.shipcraft.toml` (changed where a criterion says), item 002 at `docs/items/item-002-rounds-and-sha.md`, `brief-red.md` and `brief-green.md` at `.shipcraft/briefs/`, and a `.gitignore`. The fake `codex` RED is item 006's (it writes `crates/demo/tests/red case.rs`).

13. A claude GREEN that commits: the fake `claude` writes `crates/demo/src/green.rs`, runs `git add --all` and `git commit -q -m 'feat: GREEN by the fake claude'`, then copies `lock-closed.json` over the lock and commits it alone as `chore(shipcraft): close lock 66a3beb6a1da` (the hook's close), prints `claude-green-result.json` and exits 0. `orq run <project> 002` exits 0 with nothing on stderr and exactly the twelve lines under Behavior on stdout (title `CI and review rounds, tied to the commit SHA (0.1 Pilot)`, slug `rounds-and-sha`). Afterwards `item/002-rounds-and-sha` is checked out, `git rev-list --count main..HEAD` is 3, the subjects from HEAD are `chore(shipcraft): close lock 66a3beb6a1da`, `feat: GREEN by the fake claude`, `test: RED for item 002`, the lock's bytes equal `lock-closed.json`, the tree is clean, the fake `shipcraft` recorded `status`, `red`, `status`, `status`, and `codex.runs` and `claude.runs` each hold one line.
14. A codex GREEN that leaves files: `.shipcraft.toml` with `green = { agent = "codex", model = "gpt-6.1-sol", effort = "medium" }`, the fake post-commit hook, and a fake `codex` that, as the GREEN, writes `crates/demo/src/green.rs`, prints `codex-red-events.jsonl`, writes `codex-red-last-message.txt` to its `-o` path and exits 0. `orq run <project> 002` exits 0, and stdout is the twelve lines with `orq: green started: codex (gpt-6.1-sol, effort medium)` and `orq: commit: feat: GREEN for item 002` after `orq: green ended: exit 0`: thirteen lines. Afterwards `git rev-list --count main..HEAD` is 3, the subjects from HEAD are `chore(shipcraft): close lock 66a3beb6a1da`, `feat: GREEN for item 002`, `test: RED for item 002`, HEAD~1's tree holds `crates/demo/src/green.rs`, the lock's bytes equal `lock-closed.json`, the tree is clean, `codex.runs` holds two lines, and `claude.runs` does not exist.
15. Item 006's AC 26 and AC 27 (`crates/orq-cli/tests/run_red.rs`), changed in place with their names, fakes and RED checks kept, for the new end (choice 14). `prepare` also writes `brief-green.md` (a new fixture of this item) as `.shipcraft/briefs/green.md` before its baseline commit. Then: each exits 1; stdout is exactly item 006's RED lines up to `orq: red committed: lock .shipcraft/locks/66a3beb6a1da.json`, then `orq: green started: claude` and `orq: green ended: exit 97`; stderr is three lines, the first `orq refused: the green session changed nothing (claude, exit 97)`; `claude.calls` exists in both. Every other assert of `success` stays: the branch, `git rev-list --count main..HEAD` 1, HEAD's message, the tree, the lock's bytes, the clean tree, `shipcraft.calls`, and, for AC 27, that `codex.calls` does not exist. Nothing else in the file changes: `prepare`'s one added write, `expected`, `success` and nothing more.
16. A claude GREEN that commits and leaves the lock open (fact 2): the fake `claude` of criterion 13 without the close commit. `orq run <project> 002` exits 1. stdout is the seven RED lines, `orq: green started: claude`, `orq: green ended: exit 0`, `orq: green final message:`, then exactly these seven lines (decoded from the `result` of `claude-green-result.json`; note the backticks and the em dash):
    ```text
    orq: > The GREEN for item 900 is committed, and its lock is closed.
    orq: >
    orq: > I changed only `crates/orq-core/src/lib.rs`: `gate_echo(x)` now returns `x.saturating_add(1)`, so `gate_echo(255)` stays 255. `cargo nextest run -p orq-core` passed 44 of 44 tests. The commit hook then ran all 52 locked cases, and they all passed.
    orq: >
    orq: > There are two commits. `6b8aa31` is the GREEN commit (`feat(core): gate_echo for item 900`). The post-commit hook added `041569d` on top of it to close `.shipcraft/locks/66a3beb6a1da.json`, and that is where the branch now points.
    orq: >
    orq: > 6b8aa31 (lock closed in 041569d, now HEAD) — shipcraft: open locks: none
    ```
    stderr is three lines, the first `orq refused: lock .shipcraft/locks/66a3beb6a1da.json is still open after the green commit`. `git rev-list --count main..HEAD` is 2 and the lock's bytes equal `lock-open.json`.
17. A GREEN that says it committed and changed nothing: the fake `claude` prints `claude-green-result.json`, changes nothing and exits 0. `orq run <project> 002` exits 1; stdout ends with `orq: green final message:` and the same seven lines as criterion 16; stderr is three lines, the first `orq refused: the green session changed nothing (claude, exit 0)` and the third starting `Next: read the green session's final message above`. `git rev-list --count main..HEAD` is 1 and the tree is clean.

Expected size: 20 test cases (18 new and 2 changed), under the limit of 40 and this item's cap of 36 cases. Shipcraft counts cases, so the cap counts cases; scenarios packed inside a case are not capped. By this budget (cases per criterion):

- `orq-core` (`run_green.rs`): 1 for each of 1 to 7, 9 and 9b, and 2 for 8: 11.
- `orq-adapter-git` (`git_history.rs`): 1 for each of 10, 11 and 12: 3.
- The `orq` binary: 1 for each of 13, 14, 16 and 17 (`run_green.rs`): 4 new; 2 changed for 15 (`run_red.rs`).

A criterion's sub-cases go inside its cases, as in items 003 to 006. A packed case loops over its sub-cases with each assert labelled by its sub-case. Counted by distinct scenarios, these 20 cases hold 45: 31 in `orq-core` (1, 1, 2, 2, 4, 3, 3, 6, 2 and 7 for criteria 1 to 9 and 9b), 8 in the git adapter (3, 3 and 2), and 6 in the binary (1, 1, 2, 1 and 1). The PR says so once.

The RED may move a case between criteria but may not go past 36 cases in all, and it drops no criterion to fit. It changes no locked file but `crates/orq-cli/tests/run_red.rs`, and there only what criterion 15 says. If it cannot cover a criterion within that, it stops before `shipcraft red` and reports.
