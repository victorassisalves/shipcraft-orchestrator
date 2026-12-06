# Item 006: `orq run` slice 2, the branch and the RED (0.1 Pilot)

Status: proposal by Claude for the RED. From the spec "item pipeline (0.1)", the spec "command line (0.1)", the roadmap's walking skeleton, item 004's `docs/agents/README.md` and samples, ADR-002, ADR-003, ADR-004, ADR-009 and ADR-010. Item 005 is merged on main (PR #10, 26b8a65); this item branches from there.

The plan's item 006 (branch, RED, lock fact, GREEN, lock-closed fact) is too large for one item: it needs more than 40 cases. It is split. This item runs `orq run <project> <item>` up to the RED commit and stops at state green. The GREEN session, the lock-closed fact, the mechanical lane and Ctrl-C forwarding go to item 007; the plan's later items shift by one.

## Discovery card

- Problem: `orq run` without `--dry-run` refuses. Items 003 and 005 can plan a run and start a session, but nothing creates the item's branch, starts the RED, or does the handover item 004 measured: a codex RED in its sandbox writes files and cannot commit, a claude RED commits itself. Nothing reads the RED commit as a fact either.
- Success signal: in a temporary git repository with fake `shipcraft`, `codex` and `claude`, `orq run <project> 002` creates `item/002-rounds-and-sha` from `main`, starts the RED with the `[roles] red` agent, and ends with a commit that holds the session's files and an open lock. It then stops at green with exit 0 and a next-step line. With a codex RED, orq runs `shipcraft red` and commits; with a claude RED, orq only reads the facts. Every refusal before the branch leaves the repository as it was. Nobody types a role, a prompt or a git command.
- Out of this item: the GREEN session and the lock-closed fact (item 007); the mechanical lane (item 007); Ctrl-C forwarding, which item 005 promised to item 006 (item 007); `shipcraft pr`, CI, review and merge; worktrees; the journal and resume; a `--base` flag; the full context pack of spec-03; removing `GIT_*` or the host's variables from agent sessions; `orq status`, `pending`, `answer`, `report` and `doctor`.
- Process for this item's own RED: the Codex RED sandbox denies writes under `.git` and denies `/bin/ps`, so the RED session cannot run the temporary-repository tests. The RED session writes the tests, fixtures and stubs and stops; it does not run `shipcraft red`. The session the user talks to runs the tests, `shipcraft red` and the commit outside the sandbox, as AGENTS.md's handover steps say.

## Choices this item makes where the spec is silent

Each is the plainest reading. Change the item before the RED if one is wrong.

1. `orq run <project> <item>` (no `--dry-run`) first runs every check of `dry_run` (item 003) unchanged, so every refusal it gives stays the same. Every refusal is three lines on stderr with exit 1; a usage error is exit 2. `--dry-run` and its tests do not change.
2. The base is a parameter of the core function. The command line passes `main` in 0.1. Reason: the current branch read from git cannot tell the base from an item branch; a default branch read from `origin/HEAD` needs a remote, and a temporary test repository has none; a `--base` flag adds usage cases this item cannot afford. A later item adds `--base` without changing a case here.
3. Preconditions, checked in this order after `dry_run` and before any change: the item is on the behavior lane; the item has a path inside the project; the file name gives a branch name; the project is the top folder of a git checkout; the checked-out branch is the base; the working tree has no change (untracked files count, ignored files do not); the item file is committed at HEAD; `shipcraft status` (already read by `dry_run`) shows no open lock; the item's branch does not exist; the RED brief exists. Any failure is a refusal, no git write happens and no session starts. A dirty tree's Next line says to commit (the item file included) or stash on the base, then run again.
4. The mechanical lane is refused after `dry_run` and before any change, with no branch and no fact applied. Reason: a mechanical change is committed directly once its tests pass (AGENTS.md), so its branch and its commit belong to one step; creating the branch here would leave item 007 a branch it must refuse as already existing. The item stays queued, which agrees with `Item::tracked` (a mechanical item moves only on `Started`).
5. Open locks on the base are refused. Item 003 left "what an open lock means for a run" to the resume item. Until the resume item, `orq run` (not `--dry-run`) refuses open locks, because a run that starts beside an open lock cannot tell its own RED lock from the old one. The resume item may replace this refusal, and the sub-case of criterion 7 that locks it, by saying so in its intent.
6. The branch is `item/<id>-<slug>`, where `<slug>` is the file name `item-<id>-<slug>.md` without `item-<id>-` and `.md`. A file name that does not have that form (or whose slug is empty) is refused; the Next line says to rename the file.
7. `ItemSpec` gains a path, additively: `with_path` and `path`. `new` leaves it `None`. `ItemFiles` sets it by comparing the canonical project with the canonical file: a file inside the project gets its path relative to the project, with `/` separators and no `.` or `..` part. This is the same for a load by id, by relative path (`./` included), by absolute path, and through a project path that is not canonical, so item 003's locked equality of those loads still holds. A file outside the project keeps the path as given. `run_red` refuses a path that is absolute or has a `..` part, before any git call, as `orq refused: item file <path> is outside the project`. An item with no path is refused, since the prompt and the branch need it.
8. A branch that already exists is refused before any change. Its Next line says how to recover, since no resume exists yet: `Next: start over with git branch -D <branch> (this drops any commit on it), or finish the item by hand on <branch>`.
9. Facts: `Started` is applied when the branch was created and checked out. `SpecReady` is applied right after; its fact is that the item file is committed at the base's HEAD, where the branch starts, and that `dry_run` passed (the item has a frozen interface). `RedCommitted` is applied by the fact in choice 13. The item is `Item::tracked(Lane::Behavior, Caps { ci: 2, review: 2 })`; the caps are placeholders, since this item never reaches a PR. The `Item` stays inside `run_red` until the journal item; no test observes the facts, only the progress lines and the result.
10. The RED brief is read through a new port, `ShipcraftBriefs::brief`, from `.shipcraft/briefs/red.md`, because Shipcraft writes it. A missing brief is refused before any change. Reason: the prompt starts with the brief (item 005), and orq invents no default text. The prompt is `PhasePrompt::new(Phase::Red, brief, item, path)` with no environment names, so its names line says `none`.
11. The session runs in the checkout's top folder (from git, absolute), on the item's branch, with the `[roles] red` role, `Phase::Red`, permission `Auto`, and a timeout given to the core function. The command line passes a fixed 60 minutes in 0.1. Item 004 measured no RED duration beyond a hang killed after 10 minutes; 60 minutes is a guess with room, and a later item may read it from configuration.
12. What happens after the session is decided by facts, never by what the session said, whatever its exit code or timeout (spec-01, "No state change happens without its fact"). Let `committed` be the paths changed on HEAD since its merge base with the base, and `dirty` the paths that differ in the index or the working tree.
    First, the branch checked out must still be the item's branch; otherwise refused, nothing staged. Then one table decides. A "lock path" is a path `.shipcraft/locks/<name>.json` with no `/` in `<name>`.

    | `committed` | `dirty` | What orq does |
    |---|---|---|
    | empty | empty | (d) refused: the session changed nothing |
    | empty | holds a lock path | (b) a codex RED that ran `shipcraft red` in its sandbox: stage every change, commit, then the RED fact |
    | empty | not empty, no lock path | (c) a codex RED that left the lock to the handover: `shipcraft red`, stage every change, commit, then the RED fact |
    | not empty | empty | (a) a RED that committed itself (claude): the RED fact, nothing staged |
    | not empty | not empty | refused: a partial RED, nothing staged and `shipcraft status` not run |

    Before rows (b) and (c) stage anything, each lock path in `dirty` that `is_committed` says is in HEAD's tree (a lock of the base the session changed or deleted) is refused as `orq refused: the red session changed <path>, which orq never commits`. HEAD is still the base's tip in those rows, so `is_committed` answers for the base. A new lock (untracked or added) passes. Reason: locks are never edited by hand (AGENTS.md, ADR-003), ADR-009 refuses edits to the lock folder, and the base already holds closed locks (seven in this repository).
    Reason for the partial row: after a commit that opens a lock, the hook judges every later commit as a GREEN commit, so orq never commits leftovers; and `shipcraft red` after a partial commit was never measured.
13. The RED fact, the same check in cases (a), (b) and (c): first, after orq's own commit only, `dirty` read again must be empty (otherwise refused); then `committed` is read again and `shipcraft status` is run, and exactly one of its open locks must be among `committed`. Zero is refused as "no open lock committed": a session that committed tests and no lock, or one that overshot into the GREEN and closed its lock, lands there. Two or more are refused as "more than one open lock committed". The base has no open lock (choice 5), so the one open lock was opened on the branch.
    Reason: Shipcraft already reports open locks through its command line (ADR-003, "talks to Shipcraft only through its command line"), with its own checks, so a parser in orq would copy Shipcraft's rules. orq parses no lock JSON, in the core or in an adapter. This departs from the plan's "lock JSON parsed in an adapter". If that departure is refused, a `LockRead` port in `orq-adapter-shipcraft` reads `state` from format-5 JSON, with fixtures from 81f053b (open) and 01a8b16 (closed), and this choice changes before the RED.
    Checked on 2026-12-05 with Shipcraft 2.97.0 in scratch clones of this repository: status prints an open lock as `shipcraft: open locks: .shipcraft/locks/079897403557.json`, relative to the top folder, the form git prints (at 81f053b); a lock the hook closed is not listed (`open locks: none` at 01a8b16); status reads the working tree, so an untracked open lock is listed.
14. orq stages every change of the working tree with `git add --all` run in the top folder, never a list of paths. The tree was clean before the session, so every change is the session's or `shipcraft red`'s. This set is what `git status --porcelain=v1 -z --untracked-files=all --no-renames` lists: paths with spaces or a newline, each file of a new folder, both sides of a rename, deletions, and no ignored file (see Limits). No path goes through a command line, so none needs quoting. Measured with git 2.54.0: `git add -A -- <path>` fails with `fatal: pathspec '<path>' did not match any files` on a deletion the session already staged (`git mv`), which a path list would hit.
15. The commit message is `test: RED for item <id>`, the form of the gate's RED commit (`test: RED for item 900`, `docs/agents/samples/git-commit-red-hook.txt`) and of item 005's RED commits, which the commit-msg hook accepted. The hook (`shipcraft check --commit-msg`) judges the commit's content against the locks; no message rule was found in Shipcraft 2.97.0's strings beyond a replace commit's reason. orq runs `git commit -m <message>`: the hooks run, never `--no-verify`. orq never edits a lock or a hook and never runs `shipcraft red --redo` or `--replace`.
16. `shipcraft red` is run with the single argument `red`, as AGENTS.md and the gate ran it. Shipcraft 2.97.0 also takes `--base <ref>`; orq does not pass it (see Limits).
17. Refusal text:
    - A Shipcraft refusal (from `shipcraft red`, or from the commit-msg hook on stderr of `git commit`) passes through verbatim, as in item 003. So does `Err(Refused(..))` from the agent runner. Neither gets orq's recovery Next line.
    - `dry_run`'s refusals and item 003's mapping of Shipcraft's tool errors do not change.
    - `Missing { program }` from a git or agent port gives `orq refused: <program> is not installed or not on PATH`, `Why: orq run starts <program> and could not find it`, and, before the branch exists, `Next: install <program> or put it on PATH, then run again`.
    - `Failed { what, detail }` from a git or agent port gives `orq refused: <what> failed` and `Why: <detail>`.
    - After `create_branch` succeeded, every refusal orq writes itself has this Next line: `Next: set aside the session's files (git stash push --include-untracked), then git switch <base> && git branch -D <branch> to start over (this drops any commit on <branch>), or finish the item by hand on <branch>`.
    - Where a criterion does not quote a Why or Next line, its words are the GREEN's, as in item 003; each refusal still has exactly three lines.
18. Ports: the core reaches git through two new traits, `VcsRead` (reads) and `VcsWrite` (writes), and Shipcraft's brief files and `shipcraft red` through two new traits, `ShipcraftBriefs` and `ShipcraftRed`, so item 007 can read the GREEN brief with a fake that stubs nothing else. No existing trait gains a method. The core function takes them in a `RunPorts` value built by a constructor with seven references (clippy's limit is seven), so the function has six parameters. `RunPorts` holds exactly what `run_red` needs and never grows; a later function (item 007's GREEN, the PR item) takes its own ports value.
19. The git adapter is a new crate `orq-adapter-git` with no external dependency. It is named for the tool it runs, not `orq-adapter-vcs`: hosting (`gh`) is the other half of the "version control and hosting" port and will be its own crate, and `GitCli` implements both git traits. The PR changes the adapters row of `docs/architecture.md` from "`orq-adapter-<port>`: one implementation of one port" to "`orq-adapter-<port or tool>`: the implementation of one outside system's ports", changes the `[layers.adapters]` comment of `architecture/blueprint.toml` to match, and names ADR-004 for it. It runs `git` with an explicit program option (`with_program`), as the other adapters do.
20. Test safety, blocking. Shipcraft's commit hook runs the whole suite, and git can export `GIT_DIR`, `GIT_INDEX_FILE`, `GIT_WORK_TREE` and the like to a hook (this session's own environment holds `GIT_EDITOR`). Also, `CARGO_TARGET_TMPDIR` is `<repo>/target/tmp`, inside the real checkout: checked on 2026-12-05, `git rev-parse --show-toplevel` run in `target` prints this repository's top folder. A git process run in a temporary folder with no `.git` of its own walks up and finds the real repository; removing `GIT_*` does not stop that. So:
    - `orq-adapter-git` removes every inherited variable whose name starts with `GIT_`, then sets `GIT_CEILING_DIRECTORIES` to the canonical parent of the canonical project on each git child, so git never finds a repository above the project. Checked with git 2.54.0: with that ceiling, git run in the project still finds the project's own `.git`, and run in a folder without one prints `not a git repository` and exits 128.
    - `with_environment` sets the children's base environment explicitly (tests cannot call `env::set_var`, which is unsafe in edition 2024).
    - Every process a test starts (`git` for setup, `orq`, and through `orq` the fakes) removes every `GIT_*` variable, sets `GIT_CEILING_DIRECTORIES` to the test's canonical temporary folder, and sets `HOME` and `XDG_CONFIG_HOME` to an empty folder of the test, so the user's global git config does not reach it.
    - Each temporary repository sets its own `user.name`, `user.email`, `commit.gpgsign=false` and `core.hooksPath` to an empty folder, unless a test installs a fake hook on purpose.
21. `orq run` prints each progress line on stdout as it happens, through a callback the core calls, and the refusal on stderr. Every progress line starts with `orq: `. Refusals are three lines: `<by> refused: …`, `Why: …`, `Next: …`. A refusal before the branch is created prints nothing on stdout; the first progress line comes after `create_branch` succeeds.
22. The run stops at green with exit 0 and a `next` line that tells the user to start the GREEN by hand as AGENTS.md says. It gives no agent command line. Reasons: AGENTS.md wants the frozen interface in every prompt that starts a phase, a command given to the user included, and a multi-line interface cannot sit on one `orq: ` line; and agent arguments live only in `orq-adapter-agent` (ADR-002, ADR-004), so the core holds no agent syntax. Item 007 starts the GREEN itself, with the full `PhasePrompt`.
23. Types that will grow (`RedRun`, `RunPorts`) have private fields, a constructor where needed and accessors. The four new traits never gain a required method.
24. Criteria 26 to 28 lock what the binary prints when it stops at green, and item 007 changes that stop by design: item 007's intent says that behavior changes, so its RED may change those cases (AGENTS.md: existing tests are not contradicted "unless the change says that behavior changes"). Whether Shipcraft lets a new RED change a test of a closed lock was not checked; item 007 checks it before its RED. The durable checks are the core ones: `run_red` stays frozen, and item 007 adds a new function beside it.

## Behavior

### `run_red` (`orq-core`)

`run_red(project, item, base, timeout, &ports, progress)` runs these steps in order. The first refusal ends the run and returns `Err`.

1. `dry_run(project, item, shipcraft, items)`. Its refusal is returned unchanged, and no other port is called.
2. Lane: mechanical is refused with `orq refused: item <id> is on the mechanical lane, which orq run does not take yet` and `Next: commit it directly once its tests pass, as AGENTS.md's mechanical lane says`.
3. Path: `item.path()` `None` is refused with `orq refused: item <id> has no file path`. An absolute path, or one with a `..` part, is refused with `orq refused: item file <path> is outside the project`. A file name (the part after the last `/`) that is not `item-<id>-<slug>.md` with a non-empty `<slug>` is refused with `orq refused: item file <path> is not named item-<id>-<slug>.md`.
4. `vcs.root()`. Its error is refused as in choice 17.
5. `vcs.current_branch()` must equal `base`; otherwise `orq refused: orq run starts from <base>, and <current> is checked out`.
6. `vcs.changed_paths()` must be empty; otherwise `orq refused: the working tree has changes`, with a Next line that says to commit (the item file included) or stash them on `<base>`, then run again.
7. `vcs.is_committed(path)` must be true; otherwise `orq refused: item file <path> is not committed on <base>`.
8. The plan's open locks must be none; otherwise `orq refused: open locks on <base>: <paths joined by ", ">`.
9. `vcs.branch_exists(branch)` must be false; otherwise `orq refused: branch <branch> already exists`, with the Next line of choice 8.
10. `briefs.brief(Phase::Red)`: `Ok(None)` is refused with `orq refused: no RED brief (.shipcraft/briefs/red.md)`; an error as in choice 17.
11. `vcs_write.create_branch(branch)`; its error is refused as in choice 17, with the Next line for before the branch. Then progress `orq: item <id>: <title>` and `orq: branch <branch> created from <base>`; apply `Started` and `SpecReady`.
12. Progress `orq: red started: <red role>` (the role as `Role` prints it). `agents.run(request)` with the request of choice 11 and the prompt `PhasePrompt::new(Phase::Red, brief, item, path).to_string()`. `Err` (no process started) is refused as in choice 17, with no further step and no `red ended` line.
13. Progress `orq: red ended: <how>`, where `<how>` is `exit <code>`, `ended by a signal` (exit `None`, not timed out), or `timed out after <seconds> s` (the request's timeout in whole seconds).
14. `vcs.current_branch()` must be the item's branch; otherwise `orq refused: the red session left <branch>: <current> is checked out`.
15. Read `committed = vcs.changed_since(base)`, then `dirty = vcs.changed_paths()`, and follow the table of choice 12. The refusals:
    - (d) `orq refused: the red session changed nothing (<agent>, <how>)`.
    - Partial: `orq refused: the red session left a partial RED (<agent>, <how>)`.
    - In rows (b) and (c), before anything else, for each lock path in `dirty` in order, `vcs.is_committed(lock path)`; the first that is true gives `orq refused: the red session changed <path>, which orq never commits`.
16. In case (c): `red.red()`; its refusal is returned verbatim; on success, progress `orq: shipcraft red: locked <path>` (the path it returns).
17. In cases (b) and (c): `vcs_write.stage_all()`, then `vcs_write.commit("test: RED for item <id>")`, then progress `orq: commit: test: RED for item <id>`. A hook's Shipcraft refusal is returned verbatim; a `Failed` gives `orq refused: git commit failed`.
18. The RED fact (choice 13), in cases (a), (b) and (c). After orq's commit only: `vcs.changed_paths()` must be empty, otherwise `orq refused: the working tree has changes after the RED commit`. Then `vcs.changed_since(base)` and `shipcraft.status()`, in that order. No open lock among `committed`: `orq refused: no open lock committed on <branch>`. Two or more: `orq refused: more than one open lock committed on <branch>: <paths joined by ", ">`, in status's order.
19. Apply `RedCommitted`; the state is green. Progress `orq: red committed: lock <lock path>`, then `orq: stopped at green: orq run starts the GREEN session in a later version`, then the `next` line. Return `Ok(RedRun)`.

The `next` line is exactly:

```text
orq: next: start the GREEN session by hand as AGENTS.md says, with the [roles] green agent (<green role as Role prints it>), .shipcraft/briefs/green.md, and the frozen interface of <path> in its prompt
```

The progress lines of a codex RED that left files and no lock (case c), with the repository's roles, in order:

```text
orq: item <id>: <title>
orq: branch item/<id>-<slug> created from main
orq: red started: codex (gpt-6.1-sol, effort medium)
orq: red ended: exit 0
orq: shipcraft red: locked .shipcraft/locks/66a3beb6a1da.json
orq: commit: test: RED for item <id>
orq: red committed: lock .shipcraft/locks/66a3beb6a1da.json
orq: stopped at green: orq run starts the GREEN session in a later version
orq: next: start the GREEN session by hand as AGENTS.md says, with the [roles] green agent (claude), .shipcraft/briefs/green.md, and the frozen interface of <path> in its prompt
```

Case (b) has no `shipcraft red` line. Case (a) has neither the `shipcraft red` line nor the `commit` line. Unlike item 003's plan, these lines are checked as an exact list: no other line comes between them.

### The ports' adapters

- `ShipcraftCli` (existing crate) implements `ShipcraftBriefs` and `ShipcraftRed`:
  - `brief(phase)` reads `<project>/.shipcraft/briefs/<phase.name()>.md`. A file that does not exist is `Ok(None)`; another read error is `Failed { what: ".shipcraft/briefs/<name>.md", detail }`. It never runs the program.
  - `red()` runs the program with the single argument `red` in the project. Exit 0 with a stdout line holding `RED locked at <path>: ` returns `<path>`. Exit 0 without that line is `Failed { what: "shipcraft red", .. }`. Exit 1 with a refusal on stderr is that refusal (as `status` reads it); any other exit is `Failed { what: "shipcraft red", .. }` with the exit code and stderr; a program that cannot be found is `Missing`.
- `ItemFiles` sets `ItemSpec::path` as in choice 7.
- `GitCli` (new crate) runs each git child with the working directory the project, standard input `/dev/null`, and the environment of choice 20 (base environment minus every `GIT_*` variable, plus its own `GIT_CEILING_DIRECTORIES`):
  - `root`: `git rev-parse --show-toplevel`. Not a git checkout is `Failed { what: "git rev-parse", detail }` with git's `not a git repository` in the detail. When its canonical output is not the canonical project, the same `what`, with a detail that names the project.
  - `current_branch`: `git symbolic-ref --quiet --short HEAD`; a detached HEAD is `Failed { what: "git symbolic-ref", .. }`.
  - `branch_exists(name)`: `git show-ref --verify --quiet refs/heads/<name>`; exit 0 is true, exit 1 is false.
  - `changed_paths`: `git status --porcelain=v1 -z --untracked-files=all --no-renames`, each record's path after its three status characters, sorted by byte order. A path that is not UTF-8 is `Failed { what: "git status", .. }`.
  - `changed_since(base)`: `git diff --name-only -z --no-renames <base>...HEAD --` (since HEAD's merge base with `base`), sorted.
  - `is_committed(path)`: `git --literal-pathspecs ls-tree -z --full-tree HEAD -- <path>` prints one entry of type `blob` whose path is exactly `path`. A folder is false. An absolute path, or one with a `..` part, is `Ok(false)` without running git.
  - `create_branch(name)`: `git switch -c <name>`.
  - `stage_all`: `git add --all`.
  - `commit(message)`: `git commit -m <message>`. A failure whose stderr holds a line of the form `<by> refused: ` such that `Refusal::verbatim` accepts the text from that line to the end is `Refused` with that refusal. Any other failure is `Failed { what: "git commit", detail }` with the exit code and the last line of stderr that is not blank.
  - Other failures of each command are `Failed { what: "git <subcommand>", detail }`; a program that cannot be found is `Missing { program }`.

### The command line

- `orq run <project> <item>` builds `ShipcraftCli::new`, `ItemFiles::new`, `GitCli::new` (all on `<project>`) and `AgentCli::new()`, calls `run_red` with the base `main` and a timeout of 60 minutes, prints each progress line on stdout as it comes, and exits 0 on `Ok`. On `Err` it prints the refusal on stderr and exits 1.
- `--dry-run`, `--version` and the usage errors behave as today. The usage line becomes `orq: usage: orq run <project> <item> [--dry-run] | orq --version`.

### Limits and open points for later items (not tested here)

- Live checks after the GREEN, by hand, recorded in the PR (item 005 deferred them here; no fake can cover them): run `orq run` once on a throwaway item with the real codex RED. While codex runs a command, `ps -o pid,ppid,pgid,sess` shows whether its children stay in the session's process group. After the run, the final message shows whether codex wrote its `-o` file under `temp_dir()`, outside its sandbox. The same run confirms that `shipcraft red` without `--base` locks the right files on a branch made from `main`. If it does not, the RED step is repaired in a new item before item 007 relies on it.
- A lock written inside the Codex sandbox can list cases that fail only there (item 005's RED commit 81f053b lists two that `/bin/ps` broke). orq commits that lock as it is; the hook and the reader of the PR judge it.
- A session that timed out may have left half-written tests. orq still follows the facts, so `shipcraft red` may lock them. The hook judges the commit; whether a timeout should stop the run before `shipcraft red` is for the journal item.
- A file the session writes under an ignored path (this repository ignores `.env.*`, `*.pem` and `*.key`) is not staged: AGENTS.md's handover uses `add -f` on a known file list, and orq has no such list. If the lock names that file, the hook refuses the commit and the refusal passes through.
- A lock of the base that a claude RED changes and commits itself (row a) is not checked by orq; the hook judges that commit.
- orq captures the output of `shipcraft red` and of the commit hook, and each runs the whole suite: nothing is shown for minutes, and neither has a timeout.
- Agent sessions inherit orq's `GIT_*` variables (item 005's adapter removes only `SHIPCRAFT_*`). orq started by a person has none from a hook; orq started inside a hook would. A later item may remove them.
- A refusal after the branch was created leaves the branch and the session's files. With no resume, the Next line of choice 17 gives the commands to start over.
- `shipcraft check`'s refusal on stderr of `git commit` is assumed to have the three-line refusal form of item 003; only an accepted RED commit was captured (`git-commit-red-hook.txt`).
- The base is fixed to `main` on the command line. A project whose default branch has another name needs the `--base` flag of a later item.
- orq reads roles from `.shipcraft.toml` (item 003), while AGENTS.md says to start phases with the roles `shipcraft status` names. They agree today (the live status roles line matches the file).
- The tests strip `GIT_*` and set `HOME`, so the machine's system git config (`/etc/gitconfig`) still applies to temporary repositories.
- Ctrl-C on orq does not reach the session's process group (item 005); item 007 handles it.

### Samples the fakes replay

Tags say where each sample comes from.

- Live, item 004 (Shipcraft 2.96.0): `docs/agents/samples/shipcraft-red-stdout.txt` and `shipcraft-red-stderr.txt`, copied as `red-stdout.txt` and `red-stderr.txt` into `crates/orq-adapter-shipcraft/tests/fixtures/` and `crates/orq-cli/tests/fixtures/`. The stdout names `.shipcraft/locks/66a3beb6a1da.json`. Also `codex-red-events.jsonl`, `codex-red-last-message.txt` and `claude-green-result.json`, copied into `crates/orq-cli/tests/fixtures/` for the fake agents (orq reads only their exit code here).
- Live, a format-5 open lock: `git show 81f053b:.shipcraft/locks/079897403557.json`, copied as `crates/orq-cli/tests/fixtures/lock-open.json`. The fakes write it as `.shipcraft/locks/66a3beb6a1da.json`, so the file matches the stdout they print. orq never reads its content. The closed lock (01a8b16) is not needed, since orq reads lock states through `shipcraft status` (choice 13).
- Live: the existing `crates/orq-cli/tests/fixtures/status.txt` (item 003, unchanged; it is a locked file). The run never reads the status's branch line (the branch comes from git), so its branch does not have to match the temporary repository. Made for this item, not captured: `crates/orq-cli/tests/fixtures/status-open-lock.txt`, a copy of `status.txt` with its line `shipcraft: open locks: none` replaced by `shipcraft: open locks: .shipcraft/locks/66a3beb6a1da.json` (the form of `crates/orq-adapter-shipcraft/tests/fixtures/one-lock.txt`), the form checked in choice 13.
- Live: `.shipcraft/briefs/red.md` (Shipcraft 2.95.0), copied as `brief-red.md` into `crates/orq-adapter-shipcraft/tests/fixtures/` and `crates/orq-cli/tests/fixtures/`. The existing `item-002-rounds-and-sha.md` and `shipcraft.toml` of `crates/orq-cli/tests/fixtures/` are reused unchanged. The refusal of item 003 (`refusal.txt`) is reused for the `red` and hook refusals.

## Frozen interface

Additions only. Everything items 001 to 005 froze stays as it is.

Crate `orq-core`, exported at the crate root, still with no dependency:

```rust
use std::path::PathBuf;
use std::time::Duration;

impl ItemSpec {
    /// The item file's path, relative to the project. `new` leaves it `None`.
    pub fn with_path(self, path: &str) -> ItemSpec;
    pub fn path(&self) -> Option<&str>;
}

/// Port: what orq reads from version control. Never gains a required method.
/// Paths are relative to the checkout's top folder.
pub trait VcsRead {
    /// The checkout's top folder, absolute. `Failed` when the project is not that folder.
    fn root(&self) -> Result<PathBuf, ToolError>;
    /// The branch checked out. `Failed` on a detached HEAD.
    fn current_branch(&self) -> Result<String, ToolError>;
    fn branch_exists(&self, name: &str) -> Result<bool, ToolError>;
    /// Every path that differs in the index or the working tree, untracked included,
    /// ignored excluded, both sides of a rename; sorted.
    fn changed_paths(&self) -> Result<Vec<String>, ToolError>;
    /// Every path changed on HEAD since its merge base with `base`; sorted.
    fn changed_since(&self, base: &str) -> Result<Vec<String>, ToolError>;
    /// Whether `path` is a file in HEAD's tree.
    fn is_committed(&self, path: &str) -> Result<bool, ToolError>;
}

/// Port: what orq changes in version control. Never gains a required method.
pub trait VcsWrite {
    /// Creates `name` at HEAD and checks it out.
    fn create_branch(&self, name: &str) -> Result<(), ToolError>;
    /// Stages every change of the working tree, untracked included, ignored excluded.
    fn stage_all(&self) -> Result<(), ToolError>;
    /// Commits the index. The hooks run; a three-line tool refusal printed by a hook is `Refused`.
    fn commit(&self, message: &str) -> Result<(), ToolError>;
}

/// Port: Shipcraft's phase briefs. Never gains a required method.
pub trait ShipcraftBriefs {
    /// The text of `.shipcraft/briefs/<phase>.md`; `Ok(None)` when it does not exist.
    /// Never runs the program.
    fn brief(&self, phase: Phase) -> Result<Option<String>, ToolError>;
}

/// Port: `shipcraft red`. Never gains a required method.
pub trait ShipcraftRed {
    /// Runs `shipcraft red` in the project and returns the lock path it prints.
    fn red(&self) -> Result<String, ToolError>;
}

/// The ports `run_red` uses. Never grows.
pub struct RunPorts<'a> { /* private fields */ }
impl<'a> RunPorts<'a> {
    pub fn new(
        shipcraft: &'a dyn ShipcraftRead,
        briefs: &'a dyn ShipcraftBriefs,
        red: &'a dyn ShipcraftRed,
        items: &'a dyn ItemSource,
        vcs: &'a dyn VcsRead,
        vcs_write: &'a dyn VcsWrite,
        agents: &'a dyn AgentRunner,
    ) -> RunPorts<'a>;
}

/// Where `run_red` stopped: state green, after the RED commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RedRun { /* private fields */ }
impl RedRun {
    pub fn item(&self) -> &ItemSpec;
    /// "item/<id>-<slug>".
    pub fn branch(&self) -> &str;
    /// The open lock the RED commit added, as `shipcraft status` prints it.
    pub fn lock(&self) -> &str;
}

/// `orq run` without `--dry-run`, up to the RED commit, in the order under Behavior.
/// `progress` gets each progress line, without a newline, as it happens.
pub fn run_red(
    project: &str,
    item: &str,
    base: &str,
    timeout: Duration,
    ports: &RunPorts<'_>,
    progress: &mut dyn FnMut(&str),
) -> Result<RedRun, Refusal>;
```

New crate `orq-adapter-git` (depends on `orq-core` only):

```rust
use std::path::Path;

/// Runs `git` in the project, with every `GIT_*` variable removed from its environment
/// and `GIT_CEILING_DIRECTORIES` set to the canonical parent of the project.
pub struct GitCli { /* private fields */ }
impl GitCli {
    /// `git` from PATH, with orq's environment as the base; a missing one is `Missing { program: "git" }`.
    pub fn new(project: &Path) -> GitCli;
    /// Runs that program; a missing one is `Missing { program: <that path> }`.
    pub fn with_program(project: &Path, program: &Path) -> GitCli;
    /// The children's base environment is exactly these variables, minus every `GIT_*` one,
    /// plus the adapter's own `GIT_CEILING_DIRECTORIES`.
    pub fn with_environment(self, vars: &[(&str, &str)]) -> GitCli;
}
impl orq_core::VcsRead for GitCli {}
impl orq_core::VcsWrite for GitCli {}
```

Crate `orq-adapter-shipcraft` (no new dependency):

```rust
impl orq_core::ShipcraftBriefs for ShipcraftCli {}
impl orq_core::ShipcraftRed for ShipcraftCli {}
```

`orq-cli` depends on `orq-adapter-agent` and `orq-adapter-git` too. Its interface: `orq run <project> <item> [--dry-run]` and `orq --version`, with the usage line `orq: usage: orq run <project> <item> [--dry-run] | orq --version`, and the output and exit codes under Behavior.

Blueprint change: `[layers.adapters] crates = ["orq-adapter-agent", "orq-adapter-git", "orq-adapter-item-files", "orq-adapter-shipcraft"]`. The PR names ADR-003, ADR-004 and ADR-009. The RED commit carries the new manifest (with `[lints] workspace = true` and no dependency but `orq-core`), the `orq-cli` manifest change, `Cargo.lock` (no new external package), this blueprint change and the stubs, so the locked control `every_crate_follows_the_blueprint` keeps passing at the RED.

Tests live in new files: `crates/orq-core/tests/run_red.rs` and `crates/orq-core/tests/item_path.rs` (in-memory fakes, no process), `crates/orq-adapter-item-files/tests/item_path.rs`, `crates/orq-adapter-shipcraft/tests/shipcraft_phase.rs` (a fake `shipcraft`), `crates/orq-adapter-git/tests/git_cli.rs` (real temporary repositories) and `crates/orq-cli/tests/run_red.rs` (the `orq` binary with a real temporary repository and fakes). Fixtures go under each crate's `tests/fixtures/`, inside `test_globs`. No test runs a real codex, claude or Shipcraft, or a network. No locked file of items 001 to 005 is touched.

How the temporary repositories and the fakes are built:

- Temporary folders go under `env!("CARGO_TARGET_TMPDIR")`, one per test, standard library only, canonicalized at creation. The project folder's name has a space.
- Every `git` a test starts for setup runs through one helper, which sets `current_dir` to a folder strictly inside the test's temporary folder (never that folder itself: git treats only strict ancestors as ceilings) and asserts this before it spawns; no test runs `git` without that helper. A case that breaks this rule is a wrong test.
- Every `std::process::Command` a test starts (`git` for setup, `orq`, a fake run directly) removes each variable of the test's environment whose name starts with `GIT_` (`env_remove` for each name from `std::env::vars_os()`), then sets `GIT_CEILING_DIRECTORIES` to the test's canonical temporary folder and `HOME` and `XDG_CONFIG_HOME` to an empty folder of the test.
- Every `orq-adapter-git` case builds its `GitCli` with `with_environment` holding only `PATH`, and `HOME` and `XDG_CONFIG_HOME` set to that empty folder (criteria 24 and 25 add what they say).
- A temporary repository is made with `git init -b main` and then, in its own config, `user.name`, `user.email`, `commit.gpgsign false` and `core.hooksPath` set to an empty folder of the test. Right after `git init`, the helper asserts that `<repo>/.git` exists and that `git rev-parse --show-toplevel` run there prints the canonical project, and panics otherwise, before any other git write. Its first commit holds what the case needs (`.shipcraft.toml`, the item file, the brief, a `.gitignore`).
- Fakes are POSIX `sh` scripts written at test time (mode 755), as in items 003 and 005. They print fixtures by absolute path with `/bin/cat`, single-quote every path written into them, and record their arguments into the test's folder. The fakes' folder and every record file sit in the test's folder, outside the repository: a record inside it would make the tree dirty, and `git add --all` would commit it. A fake never reads standard input (orq gives it `/dev/null`), so none blocks.
- Every fake that writes or commits (`shipcraft red`, `codex`, `claude`) first compares `pwd -P` with the canonical project written into the script, and exits 97 without writing when they differ. It creates the folders it writes into (`mkdir -p`).
- The fake `shipcraft`: for `status`, it prints `status-open-lock.txt` when `.shipcraft/locks/66a3beb6a1da.json` exists in its working directory and `status.txt` otherwise; for `red`, it copies `lock-open.json` to `.shipcraft/locks/66a3beb6a1da.json`, prints `red-stdout.txt` and `red-stderr.txt` (`>&2`) and exits 0.
- The fake `codex` (case c): writes `crates/demo/tests/red case.rs`, prints `codex-red-events.jsonl`, writes `codex-red-last-message.txt` to its `-o` path, and exits 0, committing nothing.
- The fake `claude` as RED (case a): writes `crates/demo/tests/red case.rs` and copies `lock-open.json` to `.shipcraft/locks/66a3beb6a1da.json`, runs `git add --all` and `git commit -q -m 'test: RED by the fake claude'`, prints `claude-green-result.json` and exits 0.
- Every command-line case installs all three fakes (`shipcraft`, `codex`, `claude`). A fake the case does not expect records its call and exits 97. The child's `PATH` is the fakes' folder, then a `tools` folder of the test holding a symlink to the `git` the test resolved once, then `/usr/bin:/bin`. It is never the test's own `PATH`, so no real agent or Shipcraft can run.
- A test that needs a hook writes a fake `commit-msg` into a hooks folder of its own and points `core.hooksPath` at it.

## Acceptance criteria (countable)

In `orq-core`, with in-memory fakes of the seven ports that record every call in order, a fake root `/work/project`, and the roles of the repository's `.shipcraft.toml` (red `codex (gpt-6.1-sol, effort medium)`, green `claude`). Where a criterion lists what a fake returns, the fake returns those values in that order, one per call. Unless a criterion says otherwise, `current_branch` returns `main`, then `item/002-rounds-and-sha`.

1. `ItemSpec::new(..)` has `path()` `None`; `.with_path("docs/items/item-006-run-red.md")` gives that path and keeps id, title, lane and interface; two specs that differ only in path are not equal.
2. Case (b): a behavior item `002` with path `docs/items/item-002-rounds-and-sha.md`, on `main`, and a session that exits 0. `changed_paths` returns `[]`, then `[.shipcraft/locks/66a3beb6a1da.json, crates/x/tests/a.rs]`, then `[]`. `changed_since` returns `[]`, then `[.shipcraft/locks/66a3beb6a1da.json, crates/x/tests/a.rs]`. `status` returns no open lock, then that lock open. `is_committed` returns true for the item path and false for the lock. `run_red(.., "main", 3 s, ..)` returns `RedRun` with branch `item/002-rounds-and-sha` and that lock. Progress is exactly the list under Behavior without the `shipcraft red` line, its `next` line naming `docs/items/item-002-rounds-and-sha.md`. `create_branch` was called after every read of steps 4 to 10 and before `run`. The request has the red role, `Phase::Red`, `/work/project` as its directory, the 3 s timeout, and the prompt `PhasePrompt::new(Phase::Red, <brief>, <item>, <path>).to_string()`. `stage_all` and `commit("test: RED for item 002")` were each called once; `red()` was never called.
3. Case (c): the same, but `changed_paths` returns `[]`, then `[crates/x/tests/a.rs]`, then `[]`, and `changed_since` returns `[]`, then `[.shipcraft/locks/66a3beb6a1da.json, crates/x/tests/a.rs]`. `red()` is called once, after `run` and before `stage_all`; progress holds `orq: shipcraft red: locked .shipcraft/locks/66a3beb6a1da.json` between the `red ended` line and the `commit` line.
4. Case (a), facts over words: a session that exits 1. `changed_paths` returns `[]`, then `[]`; `changed_since` returns `[.shipcraft/locks/66a3beb6a1da.json, crates/x/tests/a.rs]`, then the same; status lists the lock open on its second call. The result is `Ok`, with the line `orq: red ended: exit 1`. Neither `red()`, `stage_all` nor `commit` was called.
5. The `next` line: with a bare `claude` green role it is exactly `orq: next: start the GREEN session by hand as AGENTS.md says, with the [roles] green agent (claude), .shipcraft/briefs/green.md, and the frozen interface of docs/items/item-002-rounds-and-sha.md in its prompt`. With a codex green role, model `gpt-6.1-sol` and effort `medium`, the agent part is `(codex (gpt-6.1-sol, effort medium))`.
6. Git preconditions, each refused with its frozen first line, nothing on progress, no write call and no session. In each sub-case the recorded calls after `dry_run`'s end at the failing read, in the order of choice 3. The sub-cases: `root()` failing (only `root` recorded); current branch `item/old` with base `main`; `changed_paths()` holding one untracked file; `is_committed` false; `branch_exists` true, whose Next line is exactly the Next line of choice 8 for `item/002-rounds-and-sha`.
7. Other preconditions, each refused the same way, with no `VcsRead` call unless the step comes after `root`: a mechanical item (with a green role), whose Next line contains `AGENTS.md's mechanical lane`; an item with no path; a path `/abs/docs/items/item-002-rounds-and-sha.md` and a path `../docs/items/item-002-rounds-and-sha.md`, both `orq refused: item file <path> is outside the project`; a path `docs/items/item-002.md`; a plan with the open lock `.shipcraft/locks/a.json`; `brief` `Ok(None)`. A `roles()` of `Ok(None)` gives item 003's not-a-Shipcraft refusal and no `VcsRead` method is called.
8. Errors around the session: `create_branch` returning `Failed { what: "git switch", detail: "exit 128: boom" }` gives `orq refused: git switch failed` with nothing on progress and no `run`; `run` returning `Err(Missing { program: "codex" })` gives exactly `orq refused: codex is not installed or not on PATH`, `Why: orq run starts codex and could not find it` and the Next line of choice 17 for `main` and `item/002-rounds-and-sha`; `run` returning `Err(Refused(..))` gives that refusal unchanged. After `run` fails, no `red()`, `stage_all` or `commit`, and no `red ended` line.
9. No change: `committed` and `dirty` empty after a session with exit 0 gives `orq refused: the red session changed nothing (codex, exit 0)` with the Next line of choice 17; with `SessionEnd::new(None, true)` and a 3 s timeout, `(codex, timed out after 3 s)` and the line `orq: red ended: timed out after 3 s`; with `SessionEnd::new(None, false)`, `(codex, ended by a signal)`. No `red()`, `stage_all` or `commit`.
10. Partial and lost states, each refused with no `red()`, `stage_all` or `commit`:
    - `committed` holding a test file and `dirty` holding another file, and `committed` holding an open lock and `dirty` one file: both `orq refused: the red session left a partial RED (codex, exit 0)`, the first with the Next line of choice 17, and `status()` called only once, by `dry_run`.
    - `committed` empty and `dirty` holding `crates/x/tests/a.rs` and `.shipcraft/locks/old.json`, with `is_committed` true for `old.json`: `orq refused: the red session changed .shipcraft/locks/old.json, which orq never commits`.
    - `committed` holding a test file and no lock with a clean tree, and status listing no open lock: `orq refused: no open lock committed on item/002-rounds-and-sha`.
    - `current_branch()` after the session returning `main`: `orq refused: the red session left item/002-rounds-and-sha: main is checked out`.
11. Shipcraft refusals pass through: in case (c), `red()` returning the refusal of `refusal.txt` gives it with its text unchanged and no `stage_all`; in case (b), `commit` returning `Refused` of that refusal gives it unchanged.
12. `commit` returning `Failed { what: "git commit", detail: "exit 1: boom" }` gives `Err` with `orq refused: git commit failed` and `Why: exit 1: boom`, and no `red committed` line.
13. The RED fact: after orq's commit in case (b), a status with no open lock gives `orq refused: no open lock committed on item/002-rounds-and-sha`, and a tree still dirty gives `orq refused: the working tree has changes after the RED commit` with `status()` not run again; in case (a) with `committed` = [`crates/x/tests/a.rs`] and `dirty` empty, a status listing one open lock `.shipcraft/locks/66a3beb6a1da.json` (not in `committed`) gives `orq refused: no open lock committed on item/002-rounds-and-sha`; in case (a), a status with two open locks both in `committed` gives `orq refused: more than one open lock committed on item/002-rounds-and-sha: <a>, <b>`.

In `orq-adapter-item-files`:

14. Item 002 loaded by id, by `docs/items/item-002-rounds-and-sha.md`, by `./docs/items/item-002-rounds-and-sha.md`, by its absolute path, and by id through `ItemFiles::new(<root>/.)`, each has `path()` `Some("docs/items/item-002-rounds-and-sha.md")`.

In `orq-adapter-shipcraft`, with a fake `shipcraft`:

15. `red()` with `red-stdout.txt`, `red-stderr.txt` and exit 0 returns `.shipcraft/locks/66a3beb6a1da.json`; the fake saw exactly the argument `red` and ran in the project (both paths canonicalized).
16. `red()`: exit 1 with `refusal.txt` after another stderr line gives `Refused` with the three lines; exit 0 with stdout of `status.txt` (no `RED locked at` line) gives `Failed { what: "shipcraft red", .. }`; exit 2 gives `Failed { what: "shipcraft red", .. }`; a program path that does not exist gives `Missing` naming it.
17. `brief(Phase::Red)` on a project holding `brief-red.md` as `.shipcraft/briefs/red.md` returns its text exactly; `brief(Phase::Green)` there returns `Ok(None)`; with `.shipcraft/briefs/red.md` a folder, `brief(Phase::Red)` gives `Failed { what: ".shipcraft/briefs/red.md", .. }`; the fake never ran.

In `orq-adapter-git`, on real temporary repositories. Every case of criteria 18 to 28 builds its repositories and starts its processes as "How the temporary repositories and the fakes are built" says. A case that breaks that section is a wrong test, whatever it asserts.

18. On a repository with one commit on `main`: `root()` is the canonical project; `current_branch()` is `main`; `branch_exists("main")` is true and `branch_exists("item/x")` false. `root()` on a subfolder of the checkout gives `Failed { what: "git rev-parse", .. }`. `root()` on a folder of the test that is not a checkout gives `Failed { what: "git rev-parse", .. }` whose detail contains `not a git repository`. After `git checkout --detach`, `current_branch()` gives `Failed { what: "git symbolic-ref", .. }`.
19. `changed_paths()` on a clean tree (whose first commit holds `a.txt`, `b c.txt`, `old.txt` and a `.gitignore` with `ignored/`) is empty. After a change to `a.txt`, a deleted `b c.txt`, a `git mv old.txt renamed.txt`, an untracked `new dir/sub/t 1.rs`, an untracked file whose name holds a newline, and an ignored `ignored/f`, it is exactly the sorted list `a.txt`, `b c.txt`, `new dir/sub/t 1.rs`, `nl\nname`, `old.txt`, `renamed.txt`.
20. `changed_since("main")` is empty on `main`; on a branch with two commits that add `t/a b.rs` and change `a.txt`, it is `a.txt`, `t/a b.rs`; with, on that branch, an uncommitted change to `a.txt` and a new file `staged.json` staged with `git add`, it is still exactly `a.txt`, `t/a b.rs` (the committed list, never the working tree or the index). `is_committed` is true for a committed file with a space in its name, and false for an untracked file, an ignored file, a path that does not exist, a committed folder, and `staged.json` (staged with `git add`, not committed).
21. `create_branch("item/002-x")` leaves `item/002-x` checked out at the same commit as `main`; a second `create_branch("item/002-x")` gives `Failed { what: "git switch", .. }` and `item/002-x` stays checked out.
22. With the changes of criterion 19, `stage_all()` then `commit("test: RED for item 002")` gives a clean `changed_paths()`, a HEAD whose message is exactly `test: RED for item 002`, and a HEAD tree that holds `renamed.txt`, `new dir/sub/t 1.rs` and `nl\nname`, and not `old.txt`, `b c.txt` or `ignored/f`.
23. A fake `commit-msg` hook that prints a line and then `refusal.txt` to stderr and exits 1 gives `Refused` whose text is the three lines; a hook that prints `boom` and exits 1 gives `Failed { what: "git commit", .. }` with a detail holding `boom`; in both, HEAD did not move.
24. `GIT_*` removal: with `with_environment` holding `PATH`, `HOME`, and `GIT_DIR`, `GIT_WORK_TREE` and `GIT_INDEX_FILE` pointing into a second temporary repository, `root()` and `changed_paths()` answer for the project, and `create_branch`, `stage_all` and `commit` act on the project's repository: the project has the new branch and commit, and the second repository's HEAD, its branch list and its index file's bytes are unchanged.
25. A git program path that does not exist gives `Missing { program: <that path> }` from `current_branch()`. A recording fake `git` given by `with_program`, with `with_environment` holding `PATH`, `GIT_DIR=/nowhere` and `GIT_CEILING_DIRECTORIES=/`, records on `current_branch()` an environment with no `GIT_*` variable but `GIT_CEILING_DIRECTORIES`, which equals the canonical parent of the project.

The `orq` binary, with a real temporary repository and fakes on the child's `PATH`:

26. A codex RED: a repository on `main` whose one commit holds the live `.shipcraft.toml`, item 002 at `docs/items/item-002-rounds-and-sha.md` and `brief-red.md` at `.shipcraft/briefs/red.md`. `orq run <project> 002` exits 0 with nothing on stderr and with exactly the nine lines of case (c) on stdout, the first `orq: item 002: CI and review rounds, tied to the commit SHA (0.1 Pilot)` (the title the locked `run_dry_run.rs` checks) and the `next` line naming `docs/items/item-002-rounds-and-sha.md`. Afterwards `item/002-rounds-and-sha` is checked out, HEAD's message is `test: RED for item 002`, HEAD's tree holds `crates/demo/tests/red case.rs` and `.shipcraft/locks/66a3beb6a1da.json`, the tree is clean, the fake `shipcraft` recorded `status`, `red`, `status` in that order, and the fake `claude` never ran.
27. A claude RED: the same repository with `red = "claude"` in `.shipcraft.toml` and the fake `claude` of case (a). `orq run <project> 002` exits 0 and stdout is exactly the seven lines of case (a), with `orq: red started: claude`. The branch has exactly one commit over `main` (`git rev-list --count main..HEAD` is 1), its message is `test: RED by the fake claude`, the fake `shipcraft` never recorded `red`, and the fake `codex` never ran.
28. An untracked file in the project: `orq run <project> 002` exits 1 with exactly three lines on stderr, the first `orq refused: the working tree has changes` and the third containing `stash`, nothing on stdout, `main` still checked out, no branch `item/002-rounds-and-sha`, and neither fake agent ran. `orq run <project>` (one argument) exits 2 and prints exactly `orq: usage: orq run <project> <item> [--dry-run] | orq --version` on stderr.

Expected size: 31 test cases, under the limit of 40 and the cap of 36, by this budget (cases per criterion):

- `orq-core`: 1 for each of 1 to 5, 8, 9, 10, 12 and 13, and 2 for each of 6, 7 and 11: 16.
- `orq-adapter-item-files`: 1 for 14.
- `orq-adapter-shipcraft`: 1 for each of 15 to 17: 3.
- `orq-adapter-git`: 1 for each of 18 to 25: 8.
- The `orq` binary: 1 for each of 26 to 28: 3.

A criterion's sub-cases go inside its cases, as in items 003 and 005. A packed case loops over its sub-cases with each assert labelled by its sub-case. Counted by distinct scenarios, these 31 cases hold 77: 37 in `orq-core` (1, 1, 1, 1, 2, 5, 8, 3, 3, 5, 2, 1 and 4 for criteria 1 to 13), 5 in item files, 8 in the Shipcraft adapter (1, 4 and 3), 23 in the git adapter (4, 2, 9, 2, 1, 2, 1 and 2 for criteria 18 to 25) and 4 in the binary (1, 1 and 2). The PR says so once.

The RED may move a case between criteria but may not go past 36 in all, and it drops no criterion to fit. If it cannot cover a criterion within that, it stops before `shipcraft red` and reports. The split is then decided before a new RED: criteria 5, 27 and 28 move to item 007, and this item keeps the rest.

## Review round 1 (PR #11, one Blocking finding)

The interface is unchanged. Choice 7 said "a file outside the project keeps the path as given". With a symlink inside `docs/items` that points outside the project, the path as given is relative, so `run_red` accepted it, created the branch and started the RED with content that is not in the project's history. Choice 3 requires the item's file to be inside the project.

The rule is now: when the canonical file is not inside the canonical project, `ItemFiles` sets the path to the canonical file, absolute (`fs::canonicalize` of the file, as a string). `run_red` then refuses it with `orq refused: item file <that path> is outside the project`, before any git call, as choice 7 already says for an absolute path. A symlink whose target is inside the project still gets the target's relative path (criterion 14's rule, unchanged).

29. `ItemFiles` on a project whose `docs/items/item-900-external.md` is a symlink to `item-900-external.md` in a folder of the test outside the project: loading `900` gives `path()` equal to the canonical target, absolute, as a string. Loading by `docs/items/item-900-external.md` gives the same. A symlink `docs/items/item-901-inside.md` to `notes/item-901-inside.md` inside the project gives `path()` `Some("notes/item-901-inside.md")`.
30. The `orq` binary on a temporary repository whose one commit holds the live `.shipcraft.toml`, the RED brief and that external symlink as `docs/items/item-900-external.md` (the target, outside the repository, holds a valid behavior item with a frozen interface): `orq run <project> 900` exits 1, prints nothing on stdout, and stderr is three lines whose first is `orq refused: item file <canonical target> is outside the project`. `main` is still checked out, no branch `item/900-external` exists, and no fake agent ran.

Size: 2 new cases, 33 in all, under the cap of 36. They go in new files (`crates/orq-adapter-item-files/tests/item_outside.rs` and `crates/orq-cli/tests/run_red_outside.rs`), since the item's test files are locked; the CLI case follows the same rules for temporary repositories and fakes.

## Review round 2 (PR #11, one Blocking finding)

The interface is unchanged. Branch names were read and used in their short form, which git resolves against tags too:

- `current_branch` ran `git symbolic-ref --short HEAD`. When a tag has the branch's name, git shortens `refs/heads/main` to `heads/main`, so `orq run` refused a checkout of `main`, and after a RED it refused the item's branch as left.
- `changed_since(base)` ran `git diff <base>...HEAD`. Git resolves a bare name to `refs/tags/<name>` before `refs/heads/<name>`, so a tag named like the base changed the merge base, and the committed list.

The rule is now: a branch name is always a branch. `current_branch` reads the full reference (`refs/heads/<name>`) and returns `<name>`, the exact `refs/heads/` prefix removed. A HEAD that points elsewhere (detached) is still `Failed`. `changed_since` uses `refs/heads/<base>` in its range. Tags never count.

31. `current_branch` on `main` with a tag `main`, and on a branch `item/002-x` with a tag `item/002-x`, returns `main` and `item/002-x`.
32. A repository whose `main` has two commits, a tag `main` on the first, and a branch `item/002-x` made from the second with one commit that adds `t.rs`: `changed_since("main")` is exactly `t.rs` (with the tag as base it would also list the second commit's file).

Size: 2 new cases, 35 in all, under the cap of 36, in a new file `crates/orq-adapter-git/tests/git_tags.rs` (the item's git test file is locked), following the same rules for temporary repositories.

Repair of criterion 25 (found by the round 2 GREEN): criterion 25's recording fake `git` pinned the old command. With the round 2 rule, `current_branch` runs `git symbolic-ref --quiet HEAD` (no `--short`) and reads `refs/heads/<name>`. So in criterion 25 the fake prints `refs/heads/main`, `current_branch()` is still `main`, and the recorded arguments are exactly `symbolic-ref`, `--quiet`, `HEAD`. Output without the exact `refs/heads/` prefix is `Failed { what: "git symbolic-ref", .. }`. Nothing else in criterion 25 changes.
