# Spec: command line (0.1)

Tags: spec, v0.1

Working name of the command: `orq`. The name is an open question.

## Behavior

- `orq run <project> <item>`: takes one item through the pipeline.
- `orq run <project> <item> --worktree` runs the item in its own git worktree, `<main checkout>.orq/item-<id>`, and removes it after the merge (item 017).
- `orq run <project> <item> --pack` gives each session a context pack and records its version (item 018).
- `orq run <project> <item> --draft` starts a draft GREEN beside the RED in `<main checkout>.orq/draft-<id>` and lays its changes over the RED commit before the GREEN. Under `--queue` it holds a session slot of its own (item 050). It is refused on a project whose `.shipcraft.toml` does not set `[roles] green_start = "beside-red"` (item 049).
- `orq run <project> <item> --ci-cap=<n> --review-cap=<n>` sets the round caps (1 to 5, default 2); past a cap, the same `orq run` with a higher `--ci-cap` or `--review-cap` starts the next fix round. `--merge-wait=<minutes>` stops the merge wait after that many minutes with the PR open (default: no limit). `--notify=<program>` runs `<program> <event> <item> <pr number> <pr url> <head>` at a cap (`ci-cap`, `review-cap`), when the merge wait starts (`merge-wait`) and at the merge-wait limit (`merge-timeout`); the program must live outside the project and `<project>.orq`, must treat its arguments as data (quote them, never `eval` them), runs in `/` (use absolute paths), and must ignore arguments after the fifth, which later versions may add (item 020).

  ```sh
  #!/bin/sh
  exec /usr/bin/osascript -e 'on run argv' -e 'display notification (item 1 of argv & " " & item 2 of argv) with title "orq"' -e 'end run' "$1" "$2"
  ```
- `orq run <project> <item> --queue=<file>` takes the session and runner slots of that queue file's folder `<file>.orq` before each agent session and each `shipcraft pr` call, and waits for them; `<item>` must be an item id and the project must be listed in the file. The queue file and the project are checked before `--notify`. Start such a run from `orq queue` or as the first command of a shell job, so that it leads its process group (item 026). A relative `<file>` is resolved from the working directory as the kernel resolves `..`; `orq queue` always passes an absolute path (item 030). After the queue file, project and `--notify` checks, and before anything else of the run, it takes the item lock `<file>.orq/items/<project>-<id>.lock` until it exits, and records its pid, the item's areas and its start time there; a second `--queue` run of the same item is refused in three lines naming that pid (item 027).
- `orq status <file> [--json]`: each Now, Next and Later entry of the queue file with its state (running, can start, waits with the reason and the holder, waits for a person with the reason, done), its areas and its last attempt, and each limit as used and allowed; it holds a lock only as a shared lock for one read, which a run waits out for at most 1 s (item 035), writes no file and never fetches (item 028).
- `orq queue <file> [--once]` pulls from Now within the queue file's limits: it starts each item it can as `orq run <project> <id> --worktree --queue=<file>` plus the file's run flags, in its own process group, with its output appended to `<file>.orq/logs/<project>-<id>.log`, prints one line when it starts a child and one when the child ends, plans again when a child ends and every 30 s, never starts one item twice, fetches `origin`'s `main` before a fresh start and holds a project's fresh items while `main` is behind (item 031). It prints one line when a Now entry waits for an area or a fact, when the reason changes (item 036). It exits 0 when no child runs, no item lock is held and nothing can start; `--once` plans once and waits for its children. It refuses to run when `ORQ_SESSION` is set or when another `orq queue` holds `<file>.orq/queue.lock`, and exits 1 when a start fails, once its other children ended. On SIGINT, SIGTERM or SIGHUP it starts nothing more, sends no signal to its children, prints one `keeps running` line per live child with its pid and log and one `stopped by` line, and exits 128 + n; a second signal ends it at once; under `nohup` it ignores SIGHUP (item 032).
- `orq pending <file> [--json]`: every entry of the queue file that waits for a person, and each project whose stale base or unread state holds the queue, with an id, the reason, the expected action and command, and the evidence (the last refusal and PR of its queue log, the wrong-test report, the item file's open decisions, the journal, log, worktree and item file paths), and each item whose orq run waits for its merge; read-only, as `orq status` (items 053 and 066).
- `orq answer <pending> <choice>`: resolves a pending decision.
- `orq report <project> [<item>] [--json]`: attempts, the fix rounds orq started, attempt time, tokens and known cost per item, from the journal (item 019), and, beside each item, Shipcraft's lock and pull request numbers from `shipcraft report --json`, joined by lock (item 041), and, for a journal with a draft attempt, each drafted item's `draft:` line and the `draft trial:` lines (item 051), and, when Shipcraft's read is measured, each item's waits outside orq (the stop rows to the next rerun or the merge, and Shipcraft's wait before each merge) with a median over the merged items; human minutes, the effort, stay not measured (item 054).
- `orq doctor`: checks agents, accounts, Shipcraft version, git and runner.
- Every JSON output has a schema version.
- Exit codes: 0 ok, 1 refused with a reason and a next step, 2 usage, 128 + the signal's number when orq run is interrupted by SIGINT, SIGTERM or SIGHUP (after the three-line refusal), and when `orq queue` is stopped by one of them, after its `keeps running` and `stopped by` lines on stdout, with no refusal (item 032). After the signal, `orq run` starts no new git, gh or shipcraft process and prints no new progress line; a call already running finishes. It then exits within 3 s with no session running and within 15 s with sessions (spec-06 point 4; item 055).
- Refusals are three lines, as in Shipcraft: what was refused, why, what to do next.

### The queue commands, as shipped (0.2)

The queue file and its rules are in spec-05. This section lists the flags, exit codes and lines a person sees. In the lines below, `<file>` is the queue file's absolute path, `<log>` is `<file>.orq/logs/<project>-<id>.log`, and `<project>` is the project's name in the queue file.

`orq status <file> [--json]`

- Flags: `--json` only. Anything else is a usage error: `orq: usage: orq status <file> [--json]`, exit 2.
- Exit codes: 0 with the view, 1 when the queue file is refused (three lines on stderr), 2 usage.
- The text view starts with `orq status of <file>` and `limits: work in progress <used> of <wip>, sessions <used> of <sessions>, runners <used> of <runners>`. Then one line per project, `project <project> <path>: work in progress <n> of <wip>`, followed by the items in progress and their areas, for example `: 003 (cli), 004 (docs)`, and `; stale base: main is <n> commit behind the last fetched origin/main` when it is behind. A project whose path cannot be read prints `project <project> <path>: cannot be read: <why>`. A held item lock of a project the queue file does not name prints `project <project>: cannot be read: the queue file does not name it, but it holds the item lock of item <id>, so its work in progress cannot be gathered`, and when the held item locks cannot be listed, a line `item locks cannot be listed: <why>` follows the limits line and every project's work in progress is `?`; either makes work in progress `?` and holds every fresh start, as `orq queue` does (item 064). Then one `slot <session|runner>-<n>: <state>` line per slot in use, for example `slot session-1: held by pid <pid>` or `kept by pid <pid>, ...`.
- One line per entry: `<list> <project> <id>: <state>; areas <areas>`, and `; last <phase> <attempt> <result>` when the item has a journal row, and `; item file: <why>`, `; item lock: <why>` or `; run lock: <why>` when one cannot be read. The state is one of `running (pid <pid>)`, `can start (fresh)` or `can start (resume)`, `waits: <reason>`, `waits for a person: <reason>` or `done`. For example `now app 003: waits: shares area cli with item 001; areas cli`.
- With `card_gate = true` in a project's table (item 052, spec-05): a fresh Now item whose card has gaps shows `waits: discovery card: <gaps>`, reason `card` in the JSON. Every other `waits` or `can start` entry of that project whose card has gaps gets `; card: <gaps>` after `; last ...` and before `; item file: ...`, for example `next app 003: waits: not in Now; areas cli; card: no ## Discovery card section, no numbered line under ## Acceptance criteria`.
- The last line is `stale base: checked against the last fetched origin/main; orq status never fetches`, or `stale base: not checked; orq status never fetches`.
- `--json` prints one document with `"schema": "orq-status"` and `"version": 1`, and the keys `file`, `limits`, `projects`, `slots` and `entries`. Each project has `card_gate` (a boolean), and each item `card`: `{"complete": <bool>, "criteria": <n>, "gaps": [<names>], "text": <text>}`, in every project (item 052). The document also has `item_locks_error`: null, or why the held item locks cannot be listed (item 064).

`orq queue <file> [--once]`

- Flags: `--once` only. Anything else is a usage error: `orq: usage: orq queue <file> [--once]`, exit 2.
- Exit codes: 0 when it is done, 1 when it is refused or a child could not be started or watched (after its other children ended), 2 usage, 128 + n after SIGINT, SIGTERM or SIGHUP (130 for Ctrl-C, 129 for a closed terminal without `nohup`).
- Exit 0 says only that the queue has nothing left to do. A child that ended with exit 1 is not a success: read its log first, then `orq status <file>`. A child refused before it wrote a journal row leaves no reason in `orq status`, which shows it as `can start (fresh)`.
- Its lines, on stdout:
  - `orq queue: started <project> <id> (fresh), pid <pid>, log <log>`; `(resume)` for a resumed worktree.
  - `orq queue: <project> <id> ended with exit <n>, pid <pid>, log <log>`; `signal <n>` in place of `exit <n>` when a signal ended the child.
  - `orq queue: project <project> waits for its base: main is <n> commit behind the last fetched origin/main; nothing fresh starts in <project> until git -C <path> pull --ff-only` (`commits` when more than one).
  - `orq queue: <project> <id> waits: <reason>`, with `orq status`'s reason text for an area, no facts, an unknown project or, in a gated project, a discovery card (item 052), printed again only when the reason changes (item 036).
  - `orq queue: waiting for item locks: <project>/<id>, ...; orq status <file> shows their holders`.
  - `orq queue: done: no child runs, no item lock is held, and nothing in Now can start that this orq queue has not started already; orq status <file> says why the others wait`.
  - With `--once`: `orq queue: done (--once): every child this orq queue started has ended`.
  - After a signal: `orq queue: <project> <id> keeps running, pid <pid>, log <log>` for each live child, then `orq queue: stopped by <signal>; it starts nothing more and sends no signal to a child; children this orq queue started still running: <n>; orq status <file> shows what still runs`, where `<signal>` is `SIGINT`, `SIGTERM` or `SIGHUP`.
- Each log starts with `orq queue: starting <orq> run <project path> <id> --worktree --queue=<file>` and the file's run flags, and ends with `orq queue: pid <pid> ended with exit <n>` (or `signal <n>`).
- Refusals: a second `orq queue` on the same file is refused with `orq refused: another orq queue runs on <file> (pid <pid>, since <time>)`; with `ORQ_SESSION` set, `orq refused: orq queue does not run inside an agent session that orq started`.

`orq run <project> <item> --queue=<file>`

- `<project>` is the project's path, and it must be the path of a project in the file. `<item>` must be an item id; otherwise it is a usage error, exit 2.
- `orq queue` starts it with `--worktree` and the file's `[run] flags`.
- When no slot is free it prints `orq: no free session slot in <file> (limit <n>); orq run waits and tries again every 5 s` (`runner` for a runner slot).
- In a project with `card_gate = true`, a fresh item whose sessions would read a file without a complete card is refused before the item lock, exit 1, in three lines: `orq refused: item <id> has no complete discovery card`, a Why that names `projects.<project>.card_gate = true in <file>` and the item file's gaps, and a Next that says to write the missing parts and commit them, or to set `card_gate = false` (item 052).
- A second run of the same item is refused with `orq refused: another orq run holds item <id> of project <project> (pid <pid>, since <time>)`, exit 1.

### What orq writes (spec-06 point 3, item 067)

orq writes only what this list names. `<P>` is the main checkout and `<G>` its git common dir. `<W>` is the checkout the item runs in: `<P>`, or `<P>.orq/item-<id>` with `--worktree`. `<D>` is `<W>`'s own git dir. `<Q>` is a queue file. Each entry names the item that made it.

- In `<W>`: what the agent sessions write (items 005 and 006); what `shipcraft red` (with `--redo` and `--fix`), `shipcraft check` and `shipcraft pr` write (items 006, 009, 037, 040 and 048); what git writes when orq switches `<P>` to the item branch, adds and commits, sets the session's files aside with `git stash push --include-untracked` (which cleans and resets the checkout) and applies them back, and lays a draft over the RED with `git apply --3way` (items 006, 037 and 049). orq moves `orq-wrong-test.json` out of `<W>` when it keeps the report (item 037).
- In `<G>`: the item branch `refs/heads/item/<id>-<slug>` and its reflog; git objects (the commits on it, the stash's, the draft's); deleting the branch with `git update-ref -d` after a run that left no commit there, and `packed-refs` when git rewrites it (items 006 and 017); `refs/stash` and its reflog during a wrong-test repair (item 037).
- In `<D>`: the index, `HEAD`, `ORIG_HEAD`, `COMMIT_EDITMSG`, `AUTO_MERGE` (left by a stash apply that conflicts) and `logs/HEAD`, as git writes them for the steps above (item 006). With `--worktree`, `<D>` is `<G>/worktrees/item-<id>`, and orq writes nothing in `<P>`'s working tree or in its index `<G>/index`. orq's `git status` read takes no optional lock and never writes an index's content; on a split index, git freshens the shared index file's times, which orq puts back once git exits, but not when orq is stopped during the read (item 067).
- orq's own files: `<G>/orq/journal.jsonl` (item 012); under `<G>/orq/items/<id>/`, the packs in `packs/` (item 018), the kept wrong-test reports `wrong-test/green-<k>.json` (item 037) and the draft's readings `draft/readings-<k>.md` (item 050); `<D>/orq/run.lock` (item 012) and `<D>/orq/session.json` with its `session.json.tmp` (item 013).
- Next to the main checkout: the worktree `<P>.orq/item-<id>` and its git dir `<G>/worktrees/item-<id>` (item 017); the draft's worktree `<P>.orq/draft-<id>` and `<G>/worktrees/draft-<id>` (item 050); `<P>.orq` itself, made with the first worktree and removed when the last one leaves it empty (item 017). When `<P>.orq` is a symlink, these are where it points: spec-06 point 5 follows that link (item 060).
- Through `orq queue`: `refs/remotes/origin/main`, its reflog and the objects the fetch brings (item 031). The fetch changes only remote-tracking refs (spec-05).
- Next to a queue file: `<Q>.orq/` with `queue.lock` and `logs/<project>-<id>.log` (item 030), `items/<project>-<id>.lock` (item 027) and the slot files (item 025).
- Temporary folders: each claude session's own `orq-c<pid>-<n>` in the canonical `/tmp` (item 046), and the empty `orq-c<pid>-<n>` folders there of dead pids of the same user, which a claude session start removes (item 047); each codex session's `orq-codex-<pid>-<nanos>-<n>` under the system temporary folder (`TMPDIR`, else the platform's default) (item 045); the PR body folder `orq-pr-body-*` there too (item 009). orq removes its own. A symlinked temporary folder is followed.
- On the remote: the push of the item branch and the PR, through `shipcraft pr` (item 009).
- Programs orq starts write what they write, and orq does not bound it: git's hooks, filters and credential helpers and the background maintenance a commit can start; Shipcraft's own files (`shipcraft status` and `shipcraft report --json` included); gh's and the agents' own state; the `--notify` program (item 020).
- Never: a merge (ADR-009), a move of `main` (spec-05), a write to `<Q>`.
- A write through a symlink on these paths is refused before it happens: for the base refs (item 061), an existing worktree folder (item 017), and orq's own files (item 068). For orq's own files, that is each folder orq makes or uses below `<G>` and `<D>`, as git prints them (git resolves links in them), and `<Q>.orq` itself with its `items/` and `logs/` folders. The files orq opens in place there (the journal, the run lock, `session.json.tmp`, the queue lock, item locks, slot files and logs) are opened with `O_NOFOLLOW`, so a link put on one between orq's check and its open is refused too; a link put on a folder in that moment is not (item 068's Limits). `session.json` is emptied at a session's end through `O_NOFOLLOW` as well, and a link there or on its folder is left as it is. A pack, a reading, `session.json` and a kept wrong-test report are renamed over their name (a pack, a reading, and a report the rename could not move, through a new part file), which replaces a link there and never follows it (items 013, 018, 037, 050 and 068). `<P>.orq` and the temporary folders are followed, as above. git's own writes through linked ref and reflog folders are a later item (item 067's Limits, L2).

## Acceptance criteria

- `orq status <file> --json` passes the check of its schema table (item 028).
- `orq run` on a project without Shipcraft is refused with the reason.
- `orq doctor` names a missing agent and how to install it.
- `orq report --json` gives the fix rounds orq started per item, and `human_minutes: null` with the reason (item 019), and the top-level `shipcraft` key (item 041); an item's `phases` may hold a `draft` entry (item 051); and a top-level `outside_waits` key when an item has a wait or a merge (item 054); human minutes, the effort, stay not measured; waits outside orq are under `outside_waits` (item 054).

## Open questions

- Command name.
