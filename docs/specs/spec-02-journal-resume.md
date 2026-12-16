# Spec: attempt journal and resume (0.1)

Tags: spec, v0.1

## Behavior

- Every attempt of a phase is a row in a local store: item, phase, attempt number, agent, model, effort, session, start, end, result, tokens, pack version.
- Results: ok, wrong test, refused, failed, interrupted.
- Item 050: a draft GREEN beside the RED is a `draft` attempt; its end row carries a `join` object (outcome, counts laid, left marked and left out, reason, the kept readings' path). The queue, status and resume decisions read no `draft` row.
- When `shipmaster run` sees the item's PR merged, it appends one `merged` row per item (item, time, PR number, head, merge commit, branch, lock) after its other rows (item 065).
- A `closed` row (`"v": 1`, item, time, `"by": "migration"`, `evidence` with `source` `shipcraft-report` or `pr` and its `ref`, a Shipcraft lock id or a PR number) says that an item was closed in the migration; it sits beside the rows, as `merged` does, every well-formed one is kept, and a malformed one is a skipped line (item 133).
- A lock per worktree. A second start on a locked worktree is refused with the holder named.
- On start, the orchestrator reads the facts and the journal and resumes each item in the phase where it stopped. An attempt left open is marked interrupted and a new attempt starts. A resumed item whose open PR has no failed check, and waits for a suite check or for its review, runs `shipcraft pr` again (item 136).
- Resume never skips RED and never starts GREEN while the lock is not committed.

## Acceptance criteria

- Kill the orchestrator between RED and GREEN, start it again: the item finishes, with one RED and one GREEN commit.
- Kill it during GREEN: the open attempt is marked interrupted and a new GREEN starts from the RED commit.
- Resume with a different vendor configured for the next phase: the item finishes.
- Starting twice on the same worktree: the second is refused.
- The same event delivered twice changes nothing.
