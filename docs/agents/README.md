# Running the agents headless (item 004, the real-agent gate)

Measured on 2026-12-05 with codex-cli 0.171.0, Claude Code 2.1.332 and Shipcraft 2.96.0, on macOS, in a git worktree of this repository, with a throwaway item (`gate/004-agents`, never merged). The samples in `samples/` are the real output of those runs, with session ids replaced by zeros and paths replaced by `/work/project`, `/home/user` and `/tmp/shipcraft-review`. Later items copy them into their test fixtures.

## Result

The orchestrator needs no skipped permissions and no worktree to run a RED and a GREEN.

| Phase | Agent and mode | Writes files | Runs `shipcraft red` | Commits | What shipmaster does |
|---|---|---|---|---|---|
| RED | `codex exec -s workspace-write` plus, since item 044, `--ignore-user-config --ignore-rules -c sandbox_workspace_write.network_access=false -c sandbox_workspace_write.writable_roots=[] -c sandbox_workspace_write.exclude_slash_tmp=true (item 045) -c shell_environment_policy.include_only=[…, with `"TMPPREFIX"` after `"TMPDIR"` (item 045)] --disable apps --disable plugins --disable remote_plugin --disable browser_use --disable browser_use_external --disable in_app_browser --disable computer_use` | yes | yes, when it chooses to | no | runs `shipcraft red` when no lock was written, then `git add` and `git commit` the files the session changed and the lock, outside the sandbox |
| GREEN | `claude -p --permission-mode auto` plus, since item 044, `--setting-sources project --strict-mcp-config --no-chrome --settings <json>`; since item 046 the JSON also turns on claude's sandbox for Bash commands, with no network domain, no unsandboxed commands and no exempt command | yes | not needed | yes; the hook closes the lock; when the hook keeps the lock open on the session's own commit, shipmaster runs `shipcraft check` outside and commits the close (item 048) | reads the facts |

This is the handover path AGENTS.md already describes for a sandboxed session: the session finishes its files and stops, and someone outside the sandbox runs the remaining steps. shipmaster becomes that someone. Shipcraft's commit hook still checks the RED commit and the GREEN commit, so nothing skips verification (HR-2).

## Details

- Codex, `-s workspace-write`: the sandbox denies every write under `.git`, also with `-c sandbox_workspace_write.writable_roots=["<repo>/.git"]`; `git add` fails with `index.lock: Operation not permitted`. In a worktree the git dir is outside the workspace; in the main checkout it is inside it; both fail the same way. In one RED it ran `shipcraft red` itself (the lock was written), in another it left it to the handover. shipmaster must handle both: a lock already written, or none.
- Codex, `--approve-for-me` and `--dangerously-bypass-approvals-and-sandbox`: not tried. The first was refused by the permission classifier of the session running the gate, as a way around oversight; neither is needed.
- Claude, `-p --permission-mode auto --output-format json`: committed, and the Shipcraft hook ran and closed the lock in a follow-up commit (`chore(shipcraft): close lock <id>`). A GREEN of a two-case item took 20 s and about USD 0.58.
- Claude, with its sandbox on (item 046): in a linked worktree, claude's sandbox lets git write the main checkout's git folder (not its hooks or config), so a GREEN may commit from inside, and Shipcraft's hooks then run inside the sandbox. A locked case that fails only inside the sandbox does not make the hook refuse: it accepts the commit and keeps the lock open (item 048). If the session exited 0, shipmaster then runs `shipcraft check` outside and, if Shipcraft says the lock closes, commits `chore(shipcraft): close lock <id>`, where the hook runs the locked cases again. A commit the hook refuses inside leaves the files, and shipmaster commits them outside. A locked test that fails only inside the sandbox (process groups, Apple's git shim writing `/var/folders/…/T`, a claude fake when `/tmp` is not writable) can make a GREEN report a wrong test: run it outside the sandbox before a RED repair.
- When a session ends, times out or is stopped, shipmaster sends SIGKILL to its process group until the group is empty, for at most 3 s, and only then removes the session's temporary folder (item 047).

## How to start each session

- Codex RED: `codex exec -m <model> -c model_reasoning_effort=<effort> -s workspace-write -C <dir> --json -o <last-message-file> --ignore-user-config --ignore-rules -c sandbox_workspace_write.network_access=false -c sandbox_workspace_write.writable_roots=[] -c sandbox_workspace_write.exclude_slash_tmp=true (item 045) -c shell_environment_policy.include_only=[<the allowlist's names without the login variables, plus `"TMPPREFIX"` after `"TMPDIR"` (item 045)>] --disable apps --disable plugins --disable remote_plugin --disable browser_use --disable browser_use_external --disable in_app_browser --disable computer_use <prompt> < /dev/null` (the entries after `-o <file>` since item 044).
  - Standard input must be closed (`/dev/null`). With it open, codex prints `Reading additional input from stdin...` and waits forever: a RED hung for 10 minutes and an unknown model for 15 before they were killed.
  - Events are JSON lines on stdout: `thread.started`, `turn.started`, `item.started` and `item.completed` (agent messages, command executions, file changes, errors), then `turn.completed` with `usage` (input, cached input, output and reasoning tokens) or `turn.failed` with `error.message`. In a `--queue` run, shipmaster maps them to the session's events file as they come (item 122): agent messages and errors, each command's first line and each file change with `ok` or `failed`, and the turn's end; never a command's `aggregated_output`.
  - `-o` writes the last agent message; on a timeout it is never written.
  - An unknown model fails in 3 s with exit 1 and a `turn.failed` event.
  - Killing codex does not kill the commands it started: after a timeout, `sleep 120` kept running. shipmaster must run each session in its own process group and kill the group.
- Claude GREEN: `claude -p --permission-mode auto --output-format stream-json --verbose [--model <model>] [--effort <effort>] --setting-sources project --strict-mcp-config --no-chrome --settings <json> <prompt> < /dev/null` (the four options after the effort since item 044; the JSON denies pushing, `gh`, `shipcraft pr`, `shipcraft merge`, `shipcraft red`, `shipmaster` (and, for one release, `orq`), web tools and the tools that reach other sessions, and sets `disableAllHooks` and `disableClaudeAiConnectors`; since item 046 it also turns on claude's sandbox for Bash commands, with no network domain, no unsandboxed commands and no exempt command; shipmaster does not pass `--max-budget-usd`).
  - stdout is one JSON object (since item 116, the stream's one `result` line, read from JSON lines): `type` `result`, `subtype` `success`, `is_error`, `num_turns`, `duration_ms`, `total_cost_usd`, `usage`, `session_id` and `result` (the last message).
  - An unknown model exits 1 with `is_error` true, `terminal_reason` `api_error` and zero usage; stderr names `unrecognized_model`.
  - `[roles] green = "claude"` sets no model and no effort, so the session uses Claude Code's defaults; shipmaster passes neither flag.
- The environment (item 044): a session started from shipmaster's own environment inherits an allowlist only: `PATH`, `HOME`, `USER`, `LOGNAME`, `SHELL`, `TMPDIR`, `TERM`, `LANG`, `TZ`, `XDG_CONFIG_HOME`, `GIT_CEILING_DIRECTORIES`, `GIT_TERMINAL_PROMPT`, `CARGO_HOME`, `RUSTUP_HOME`, `RUSTUP_TOOLCHAIN`, `LC_*`, `SHIPMASTER_*`, `ORQ_*`, and its own agent's login variables (codex: `CODEX_HOME`, `OPENAI_API_KEY`; claude: `ANTHROPIC_API_KEY`, `ANTHROPIC_AUTH_TOKEN`, `ANTHROPIC_BASE_URL`, `CLAUDE_CODE_OAUTH_TOKEN`, `CLAUDE_CONFIG_DIR`). An agent that rejects one of these flags (exit not 0, empty stdout, the flag named on stderr) is a port failure, `<agent> session flags failed`, with the agent's line as Why.
- A codex session's `TMPDIR` is a fresh folder `tmp` beside its `-o` file, outside the worktree, removed when the session ends, and its `TMPPREFIX` is `<that folder>/zsh` (item 045): codex keeps `$TMPDIR` writable and `/tmp` not.
- A claude session's `CLAUDE_CODE_TMPDIR` is a fresh 0700 folder `orq-c<pid>-<n>` in `/tmp`, removed when the session ends (item 046): claude's sandbox lets commands write under that folder instead of the shared `/tmp/claude-<uid>`. A claude session start also removes the empty `orq-c<pid>-<n>` folders in `/tmp` whose shipmaster is no longer running, such as those a shipmaster killed with SIGKILL leaves (item 047). A folder with files in it stays.
- Start `shipmaster run` from a shell that is not itself sandboxed (a coordinating Claude Code session must run it outside its own sandbox), or claude sessions may refuse with `claude sandbox failed` and shipmaster cannot create their folder in `/tmp`.
- Shipcraft: `shipcraft red` prints its summary on stdout (`RED locked at .shipcraft/locks/<id>.json: … failing: …`) and the test run on stderr. `shipcraft pr` prints the CI and review results; samples of an approval and of changes requested are included.

## Draft beside the RED (trial, item 049)

What runs where:
- With `shipmaster run --draft`, right after the item's branch exists, shipmaster adds a detached worktree `F` = `<main checkout>.orq/draft-<id>` at the commit the RED starts from, and starts a draft GREEN session there, with the GREEN role, the GREEN brief and the draft rules (`DRAFT_LINES`). It gets no pack. The RED session runs as without `--draft`, in the item's checkout.
- Item 050: the draft's session file is in its worktree's own git dir (`git rev-parse --absolute-git-dir` in `F`, `<main>/.git/worktrees/draft-<id>`), so `git worktree remove --force` deletes it with `F`. The journal records the draft as a `draft` attempt: a start row before its first step, and one end row once it is over in this run (at the join, its skip, a stop before the join, a failed apply, or right after `not started`), with the session's tokens and a `join` object (`outcome`, `laid`, `conflicts`, `left_out`, `reason`, `readings`). Its readings are kept at `<common dir>/orq/items/<id>/draft/readings-<n>.md`. The queue, `shipmaster status` and resume decisions read no `draft` row.
- Item 050: under `--queue`, the draft takes a session slot, then tries a second: it keeps the first only when the second was free for the RED, and never waits. With `sessions = 1` there is no draft.
- Item 050: when `F` cannot be added, shipmaster reads the session file in `F`'s git dir; when it names a live process group, the `not started` line says `a draft session of an earlier shipmaster run may still run in it (process group <pgid>): check it with pgrep -l -g <pgid>`. shipmaster never stops that session.
- After the RED commit, shipmaster waits for the draft and joins its work as the AGENTS.md block's beside-red line says: `git add -A` in `F`, then `git diff --cached --binary --no-renames <start> -- .` with one `:(exclude,literal)` per key of the lock's `files` (and the item file, `.shipcraft/`, `orq-readings.md` and `orq-wrong-test.json`, any case spelling), applied in the item's checkout with `git apply --3way`. A conflict is left marked for the GREEN. A new GREEN session then starts from the RED commit, with the joined changes uncommitted and a note in its prompt: what was laid over, left marked and left out, the draft's readings (`orq-readings.md`) and the RED session's report.
- A draft that cannot start, or a join that cannot run (the draft failed or committed, the RED commit's parent is not the start commit, the checkout has other changes, the lock or the draft cannot be read, a submodule changed), never stops the item: shipmaster prints one line and the GREEN starts from the RED commit alone. Only a failed `git apply --3way` is a refusal, with both checkouts kept.

The AGENTS.md block (Choice 12 of item 049): without Shipcraft's key, the draft breaks line 12 ("only then implement") and, for the draft, line 16 ("both in the same checkout"). With `[roles] green_start = "beside-red"` set in `.shipcraft.toml` and `shipcraft init` run (Shipcraft 2.98.0 or later), line 18's beside-red form is the exception to both. `--draft` needs the key, and shipmaster refuses it otherwise; shipmaster does not check that `shipcraft init` ran after the key was set.

"No tests visible" holds by the prompt and the separate worktree only: the draft can read the item's checkout and the shared object store.

When shipmaster keeps the draft folder: every way but a GREEN commit after a join that left out nothing but the readings (a refusal, a skipped join, a join that left out a path the draft wrote, no GREEN commit). A draft that never started in it is removed. A kept folder makes the next run of the item start no draft. The hand step for a kept draft folder `F`:
1. Check that no process works in it: `lsof -t +d <F>` (the processes whose working folder or open files are directly in `F`) prints nothing.
2. `git worktree remove --force <F>`.
3. If `F` is already gone, `git worktree prune`.

After a SIGKILL of shipmaster, the draft runs with no timeout and keeps a session slot (`shipmaster status`: `kept by pid …, whose session still runs; session dir <main>/.git/worktrees/draft-<id>`). Stop it by hand with `kill -TERM -- -<pgid>`, the group in that folder's `orq/session.json`, then remove `F`. Removing or pruning `F` first frees the slot while the draft still runs.

The trial's measures and revert rules (from POC-054; item 049b records them):
- Which items count: the items `shipmaster report` counts in `draft trial: items with a started draft` (every join outcome but `not_started`); `draft trial: started drafts by join outcome` shows how many joined. Items whose draft did not start are counted apart. Join minutes run from `shipmaster: draft: waiting for the draft session` to the `shipmaster: join:` line.
- Measures: join minutes; critical-path minutes removed (RED start to first ready head, against the sequential journal's median); locked cases failing at the join; wrong-test redos per lock; escapes (fix items for a merged item); tokens per item, the draft included; RED refusals and RED minutes on drafted items against undrafted ones. `shipmaster report` prints all but locked cases failing at the join and escapes (its `draft trial: not measured:` line): each drafted item's `draft:` line and the `draft trial:` lines (item 051).
- Revert (drop `--draft`) when any of these holds:
  - for any of the first 3 items, in the report's order, whose `draft:` line says `laid`, `skipped` or `apply_failed` and has a known `critical path`, that critical path is longer than the no-draft median on the `draft trial: critical path median` line: the time written right before `over <k> items with no draft`, its second time (in `draft trial: critical path median 16m 00s over 2 items with a started draft, 11m 30s over 2 items with no draft` it is `11m 30s`, not `16m 00s`); when that time is `unknown`, rule 1 cannot be read from the report. The item's critical path already includes its join time, so this is the join costing more than the time it removed;
  - more than 3 of 10 items have a locked case failing at the join that the GREEN then needs more than one GREEN session for (a wrong-test repair GREEN, or a hand restart after an open lock) (`shipmaster report`'s `draft trial:` count of items that needed more after the join);
  - more than 2 wrong-test redos in 10 (`repair REDs after the join` on `shipmaster report`'s `draft trial:` line; a redo run by hand writes no row, so also read the drafted items' Shipcraft redos and take the larger count);
  - an escape traces back to a draft reading that the lock forced the GREEN to keep.
- Stop the trial (drop `--draft`; keep `green_start`) when a started draft's `draft:` line is `skipped (the draft session could not be waited for: …)`, or `skipped (the draft session ended: exit …)` and the kept draft folder shows a setup failure (a login or an env var, codex or claude missing or too old for a flag shipmaster passes, an MCP it needs). Also check any `laid` line with `laid 0, conflicts 0`: the draft laid no path. Fix it, add `--draft` again and count the 10 by hand from the next started draft.

## Live check (after every codex or claude upgrade)

Run the live checks in `docs/items/item-045-tmp-cut-and-live-check.md` and `docs/items/item-046-claude-sandbox.md` by hand after every codex or claude upgrade. Claude Code 2.1.332 is the lowest version checked; on any other version the live check must pass before shipmaster runs it.

On claude 2.1.332 some expectations of item 046's steps 1 and 2 differ from their first text: the line starting "Measured on claude 2.1.332" in that item's Live check says how (one Bash call per command, gh probed through `sh -c`, no `Applied restrictions` debug line, the agent adapter's claude-fake cases failing inside the sandbox, the Write tool not sandboxed).

## Samples

| File | What it is |
|---|---|
| `codex-red-events.jsonl`, `codex-red-last-message.txt` | A sandboxed RED: tests and stub written, handover steps in the last message |
| `codex-unknown-model-events.jsonl`, `codex-unknown-model-stderr.txt` | A failure: unknown model, exit 1 |
| `codex-timeout-events.jsonl` | A timeout: killed after 25 s while a command ran; no `turn.completed` |
| `claude-green-result.json` | A GREEN that committed; the hook closed the lock |
| `claude-unknown-model-result.json`, `claude-unknown-model-stderr.txt` | A failure: unknown model, exit 1 |
| `shipcraft-red-stdout.txt`, `shipcraft-red-stderr.txt` | `shipcraft red` locking two failing cases |
| `git-commit-red-hook.txt` | The commit hook checking the RED commit |
| `shipcraft-pr-approve.txt`, `shipcraft-pr-changes-requested.txt` | `shipcraft pr` with an approval and with Blocking findings |
