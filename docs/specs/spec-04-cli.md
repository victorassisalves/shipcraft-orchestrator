# Spec: command line (0.1)

Tags: spec, v0.1

Working name of the command: `orq`. The name is an open question.

## Behavior

- `orq run <project> <item>`: takes one item through the pipeline.
- `orq run <project> <item> --worktree` runs the item in its own git worktree, `<main checkout>.orq/item-<id>`, and removes it after the merge (item 017).
- `orq run <project> <item> --pack` gives each session a context pack and records its version (item 018).
- `orq status [--json]`: items, state, phase attempt, what each is waiting for.
- `orq pending [--json]`: what needs a person, with the evidence.
- `orq answer <pending> <choice>`: resolves a pending decision.
- `orq report <project> [<item>] [--json]`: attempts, the fix rounds orq started, attempt time, tokens and known cost per item, from the journal (item 019); Shipcraft's delivery numbers beside them come in a later item.
- `orq doctor`: checks agents, accounts, Shipcraft version, git and runner.
- Every JSON output has a schema version.
- Exit codes: 0 ok, 1 refused with a reason and a next step, 2 usage, 128 + the signal's number when orq run is interrupted by SIGINT, SIGTERM or SIGHUP (after the three-line refusal).
- Refusals are three lines, as in Shipcraft: what was refused, why, what to do next.

## Acceptance criteria

- `orq status --json` validates against its schema.
- `orq run` on a project without Shipcraft is refused with the reason.
- `orq doctor` names a missing agent and how to install it.
- `orq report --json` gives the fix rounds orq started per item, and `human_minutes: null` with the reason (item 019); human minutes stay open (roadmap).

## Open questions

- Command name.
