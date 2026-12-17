# Spec: item pipeline (0.1)

Tags: spec, v0.1

## Behavior

One command takes one item of one project from spec to merge.

- States: queued, spec, red, green, pr, ci, review, merge, done. Side states: waiting for a person, stuck.
- A mechanical item (no behavior change) skips spec and red and goes straight to green.
- A state changes only when its fact exists: the RED commit with the lock for red, the GREEN commit with the lock closed for green, the open PR for pr, checks at the PR head for ci, the review verdict for review, the merge commit for merge.
- Each phase starts a new headless session with the agent, model and effort that Shipcraft names for it.
- CI and review start together for the same commit SHA. A result for an older SHA is ignored.
- A CI failure or a Blocking finding returns the item to a fix session with the log or the notes. Past the round cap, the item becomes waiting for a person. That person's `retry` with a note starts one more fix session, which is not counted (item 150).
- A fix session has the GREEN role and starts from the judged head. For a review, it fixes the Blocking findings only. It changes product code, dependencies or config only: never a test file (the test globs of `.shipcraft.toml`), a file the test command or check names, `.shipcraft.toml` or anything under `.shipcraft/`. It never runs `shipcraft red`. A fix that changes behavior, or needs a new or changed test, takes the cycle instead: the fix session changes nothing and says why, shipmaster stops the item with a refusal that names the next step, and the session the user talks to starts a new RED session (`shipcraft red`, or `shipcraft red --fix` when the behavior shipped in a release), then a GREEN session, on the same branch. While the run waits for the merge of a green PR, a person can ask for one more change (`shipmaster answer … change --note`): a change round is a fix session with that note, which may add behavior that the item file asks for and no test covers, with no new RED; on the behavior lane it never edits the item file. Its commit goes through `shipcraft pr`, CI and the review again on the same PR, whose review judges that behavior. A change round that left nothing (the item's branch at the PR's head, a clean tree) does not stop the item: the run waits for the merge again (item 147).
- A Shipcraft refusal stops the phase and is shown verbatim.
- A wrong test reported by GREEN follows Shipcraft's repair: a new RED session with the report and never the GREEN code.
- An item that fixes behavior a release already shipped (a `Fixes release:` line in its item file) has its RED locked with `shipcraft red --fix`, with `--reported-at` and `--fixes-release` when known; shipmaster checks the values and the tag before any session, and the RED prompt names the exact command.

## Acceptance criteria

- An item with a behavior change reaches main with RED and GREEN done by different sessions.
- A mechanical item reaches main without RED.
- With CI failing twice in a row and a cap of 2, the item stops and asks for a person.
- A fix session that changes nothing, or changes a protected path (a test file, a file the test command or check names, `.shipcraft.toml` or anything under `.shipcraft/`), stops the item with a refusal that names the next step; shipmaster commits no such change and starts no RED itself. A change round that left nothing is the exception: the run waits for the merge again (item 147).
- A change a person asks for during the merge wait gives a new commit on the same PR, judged by CI and the review, or its reason and the same wait; it never changes a test, and shipmaster never merges (item 147). When the run stops after the change's commit and before it read the change on the PR, `shipmaster pending` says not to merge that PR yet (item 151).
- A review result for an outdated SHA does not move the item.
- No state change happens without its fact, even if the session says it finished.

## Out of scope

Queue, limits across items, release.
