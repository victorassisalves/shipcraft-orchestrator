# Spec: command line (0.1)

Tags: spec, v0.1

Working name of the command: `orq`. The name is an open question.

## Behavior

- `orq run <project> <item>`: takes one item through the pipeline.
- `orq run <project> <item> --worktree` runs the item in its own git worktree, `<main checkout>.orq/item-<id>`, and removes it after the merge (item 017).
- `orq run <project> <item> --pack` gives each session a context pack and records its version (item 018).
- `orq run <project> <item> --ci-cap=<n> --review-cap=<n>` sets the round caps (1 to 5, default 2); past a cap, the same `orq run` with a higher `--ci-cap` or `--review-cap` starts the next fix round. `--merge-wait=<minutes>` stops the merge wait after that many minutes with the PR open (default: no limit). `--notify=<program>` runs `<program> <event> <item> <pr number> <pr url> <head>` at a cap (`ci-cap`, `review-cap`), when the merge wait starts (`merge-wait`) and at the merge-wait limit (`merge-timeout`); the program must live outside the project and `<project>.orq`, must treat its arguments as data (quote them, never `eval` them), runs in `/` (use absolute paths), and must ignore arguments after the fifth, which later versions may add (item 020).
- `orq run <project> <item> --queue=<file>` takes the session and runner slots of that queue file's folder `<file>.orq` before each agent session and each `shipcraft pr` call, and waits for them; `<item>` must be an item id and the project must be listed in the file. The queue file and the project are checked before `--notify`. Start such a run from `orq queue` or as the first command of a shell job, so that it leads its process group (item 026). A relative `<file>` is resolved from the working directory as the kernel resolves `..`; `orq queue` always passes an absolute path (item 030). After the queue file, project and `--notify` checks, and before anything else of the run, it takes the item lock `<file>.orq/items/<project>-<id>.lock` until it exits, and records its pid, the item's areas and its start time there; a second `--queue` run of the same item is refused in three lines naming that pid (item 027).

  ```sh
  #!/bin/sh
  exec /usr/bin/osascript -e 'on run argv' -e 'display notification (item 1 of argv & " " & item 2 of argv) with title "orq"' -e 'end run' "$1" "$2"
  ```
- `orq status <file> [--json]`: each Now, Next and Later entry of the queue file with its state (running, can start, waits with the reason and the holder, waits for a person with the reason, done), its areas and its last attempt, and each limit as used and allowed; it holds a lock only as a shared lock for one read, which a run waits out for at most 1 s (item 035), writes no file and never fetches (item 028).
- `orq queue <file> [--once]` pulls from Now within the queue file's limits: it starts each item it can as `orq run <project> <id> --worktree --queue=<file>` plus the file's run flags, in its own process group, with its output appended to `<file>.orq/logs/<project>-<id>.log`, prints one line when it starts a child and one when the child ends, plans again when a child ends and every 30 s, never starts one item twice, fetches `origin`'s `main` before a fresh start and holds a project's fresh items while `main` is behind (item 031), and exits 0 when no child runs, no item lock is held and nothing can start; `--once` plans once and waits for its children. It refuses to run when `ORQ_SESSION` is set or when another `orq queue` holds `<file>.orq/queue.lock`, and exits 1 when a start fails, once its other children ended. On SIGINT, SIGTERM or SIGHUP it starts nothing more, sends no signal to its children, prints one `keeps running` line per live child with its pid and log and one `stopped by` line, and exits 128 + n; a second signal ends it at once; under `nohup` it ignores SIGHUP (item 032).
- `orq pending [--json]`: what needs a person, with the evidence.
- `orq answer <pending> <choice>`: resolves a pending decision.
- `orq report <project> [<item>] [--json]`: attempts, the fix rounds orq started, attempt time, tokens and known cost per item, from the journal (item 019); Shipcraft's delivery numbers beside them come in a later item.
- `orq doctor`: checks agents, accounts, Shipcraft version, git and runner.
- Every JSON output has a schema version.
- Exit codes: 0 ok, 1 refused with a reason and a next step, 2 usage, 128 + the signal's number when orq run is interrupted by SIGINT, SIGTERM or SIGHUP (after the three-line refusal), and when `orq queue` is stopped by one of them, after its `keeps running` and `stopped by` lines on stdout, with no refusal (item 032).
- Refusals are three lines, as in Shipcraft: what was refused, why, what to do next.

## Acceptance criteria

- `orq status <file> --json` passes the check of its schema table (item 028).
- `orq run` on a project without Shipcraft is refused with the reason.
- `orq doctor` names a missing agent and how to install it.
- `orq report --json` gives the fix rounds orq started per item, and `human_minutes: null` with the reason (item 019); human minutes stay open (roadmap).

## Open questions

- Command name.
