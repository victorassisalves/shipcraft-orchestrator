# ADR-009 amendment: the orchestrator reruns a CI job that got no runner

Date: 2026-12-15. Status: approved by the owner on 2026-12-15.

Implementation at main: not implemented; item 137 builds it. Until then shipmaster names the command and a person runs it (item 136).

## Context

On 2026-12-14 and 15 GitHub gave the macOS job no runner on most pull requests of this repository. The job ended `cancelled` after 15 minutes with no step run, and the required check failed. One or two reruns of the failed jobs were enough each time. Nothing was wrong in the code, and a person had to see the stop, ask for the rerun and start shipmaster again.

Until now every call shipmaster itself makes to GitHub is a read. The push and the pull request go through `shipcraft pr`.

## Change to the Decision section

Add the items below. Every other item of the Decision stays as it is.

- The orchestrator may ask the CI to run again the failed jobs of a pull request it opened, only when the CI's own data says that every job that failed got no runner, and at most twice for one run.
- It waits up to 60 minutes for each rerun, then stops for a person.
- It is a typed action of the orchestrator. A worker session never does it.
- It repeats the same checks on the same commit, and skips none. A check that only reports on the other jobs fails with them and is run again with them.

## Options considered

- Leave it to a person. Not taken: the stop needs no judgement, and it cost a wait on most pull requests of two days.
- Rerun every failed job once. Not taken: it would hide a flaky test, and a real failure would cost another run.
- One rerun. Not taken: most of the pull requests measured needed two.
