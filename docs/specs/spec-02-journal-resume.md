# Spec: attempt journal and resume (0.1)

Tags: spec, v0.1

## Behavior

- Every attempt of a phase is a row in a local store: item, phase, attempt number, agent, model, effort, session, start, end, result, tokens, pack version.
- Results: ok, wrong test, refused, failed, interrupted.
- A lock per worktree. A second start on a locked worktree is refused with the holder named.
- On start, the orchestrator reads the facts and the journal and resumes each item in the phase where it stopped. An attempt left open is marked interrupted and a new attempt starts.
- Resume never skips RED and never starts GREEN while the lock is not committed.

## Acceptance criteria

- Kill the orchestrator between RED and GREEN, start it again: the item finishes, with one RED and one GREEN commit.
- Kill it during GREEN: the open attempt is marked interrupted and a new GREEN starts from the RED commit.
- Resume with a different vendor configured for the next phase: the item finishes.
- Starting twice on the same worktree: the second is refused.
- The same event delivered twice changes nothing.
