# Rework baseline before the pilot

Date: 2026-12-06. Roadmap idea: "Rework baseline before the pilot" (goal G2).

This file records how much rework two projects had before the orchestrator pilot. G2 says the pilot must bring RED redos, CI rounds and review rounds per item below these numbers.

## How it was measured

- Shipcraft version: `shipcraft 2.97.0 (db70f608245d)`.
- Projects:
  - `shipcraft-public` (Shipcraft itself), branch `main`, HEAD `6b9ced04dd95`.
  - `private-project` (private), branch `main`, HEAD `cdb827e1befa`.
- Commands, run in each project's checkout, in this order:

```sh
shipcraft status
shipcraft report
shipcraft report --json
shipcraft report --github
shipcraft report --findings
shipcraft report --findings --json
```

- `report --github` was added beyond the two reports the roadmap names. It is the only source of CI rounds for shipcraft-public, whose CI runs on GitHub.
- All runs exited 0. The spec says `report`, `--github` and `--findings` write nothing and append no run-log row (items 79, 113, 121). A before/after check agreed: HEAD, branch, `git status` and the run log (`.git/shipcraft/runs.jsonl`) did not change in either project.
- The run logs cover 2026-10-27 to 2026-12-05 (private-project) and 2026-10-28 to 2026-12-05 (shipcraft-public).

## What "item" means here

Shipcraft does not know about orchestrator items. It counts in two units:

- A **lock** is one RED to GREEN cycle. Redos and lead time are per lock.
- A **PR** is one review thread. Review rounds are per PR. One PR can carry several locks; some carry 3 or 4.

## Rounds, redos and lead time

### Review rounds per PR

Source: `merged_pr` rows of `report --json`, and the `review` line of `report`.

| | shipcraft-public | private-project |
|---|---|---|
| Merged PRs with a review round | 121 | 135 |
| Mean review rounds per merged PR | 1.41 | 1.68 |
| Median / max rounds | 1 / 8 | 1 / 12 |
| Not approved on round 1 (merged PRs) | 18 (15%) | 45 (33%) |
| 3 or more rounds (merged PRs) | 10 (8%) | 18 (13%) |
| Merged PRs with a lock: mean rounds | 1.49 (91 PRs) | 1.81 (110 PRs) |
| Merged PRs without a lock: mean rounds | 1.17 (30 PRs) | 1.12 (25 PRs) |
| `review` line, all reviewed PRs | 122 PRs, 174 rounds, 39 change requests, 28 needed a 2nd round (23%) | 139 PRs, 233 rounds, 91 change requests, 50 needed a 2nd round (36%) |
| Blocking findings in review statuses (`--github`) | 52 in 173 reviewed commits | 128 in 230 of 231 reviewed commits |

The `review` line counts every reviewed PR, merged or not, so it differs slightly from the merged-PR rows.

### CI rounds

The two projects run CI in different places, so the numbers are not the same measure.

| | shipcraft-public (GitHub checks, `--github`) | private-project (local CI, run log) |
|---|---|---|
| CI runs | `acceptance` 180, `lint` 256, over 122 reviewed PRs | 286 runs |
| Red runs | `acceptance` 15 (8%), `lint` 2 (1%) | 39 `suite-red` (14%) |
| Red, then green on the same commit | 1 | 16 of 39 (41%) |
| Red, fixed by a new commit | 16 | not reported |
| CI runs per item | about 1.5 `acceptance` runs per reviewed PR | mean 2.36, median 2 per merged lock |
| Items with at least one red | at most 17 of 122 PRs (14%); the text report gives no per-PR split | 33 of 225 merged locks (15%) |

For private-project, one CI run counts for every lock in its PR. The per-lock CI counts therefore add up to 543, above the 286 runs.

### Redos per lock

`redos` is the number of successful `shipcraft red --redo` runs for a lock (item 46). It counts every repair of a RED, not only a wrong test that GREEN reported.

| | shipcraft-public | private-project |
|---|---|---|
| Locks in the run log | 107 (98 merged) | 237 (225 merged) |
| Redos, total | 39 | 43 |
| Mean redos per lock | 0.36 | 0.18 |
| Locks with at least one redo | 31 (29%) | 37 (16%) |
| Distribution (redos: locks) | 0: 76, 1: 25, 2: 4, 3: 2 | 0: 200, 1: 32, 2: 4, 3: 1 |

### Lead time

Shipcraft's DORA lead time is release time minus the time of the lock's first RED (item 76). shipcraft-public tags releases. private-project tags none, so there a merge to `main` counts as the release.

| | shipcraft-public | private-project |
|---|---|---|
| DORA lead time, median | 18 min 43 s (n 104) | 21 min 37 s (n 231) |
| DORA lead time, p90 | 2 h 5 min 26 s | 1 h 35 min 17 s |
| Lock RED to merge, median (merged locks) | 17 min 5 s (n 98) | 21 min 20 s (n 225) |
| Lock RED to close, median | 5 min 8 s | 2 min 9 s |
| Deploys per day | 2.45 (98 releases) | 3.97 (170 merges) |
| Change failure rate, rework rate | not measured: 24 shipped locks have no `change_kind` | not measured: 100 shipped locks have no `change_kind` |

## Top finding classes

Source: `report --findings`. It lists the Blocking findings in review comments on merged PRs, read through `gh`. No `--since` was given, so the window is every merged PR with a readable Blocking finding:

- shipcraft-public: 52 findings in 19 PRs, from #62 (merged 2026-10-29) to #180 (merged 2026-11-25).
- private-project: 126 findings in 44 PRs, from #24 (merged 2026-10-28) to #158 (merged 2026-12-05). The ledger notes 4 count mismatches: on PRs 82, 103 and 155 (twice), the review status names Blocking findings whose headings the reader could not read.

In both projects the largest group is "Other", the findings no class matched. Neither project defines its own `[[findings.class]]`, so only the built-in classes apply. The top three named classes follow it. The examples below summarize finding titles.

### shipcraft-public

| Rank | Class | Count | Example (summarized title) |
|---|---|---|---|
| - | Other (no class matched) | 14 | Line continuations split shell redirection operators (PR 177) |
| 1 | Paths, files and locks | 10 | A relative hooks path with `..` is shown with a wrong repository prefix (PR 175) |
| 2 | Order and overlap | 9 | `init` resolves the commit-msg hook twice in one decision (PR 175) |
| 3 | Failure paths | 6 | A local Git failure is reported as a GitHub protection result (PR 173) |

The built-in classes are written for web apps, so some findings land in odd classes. For example, symlink findings appear under "Markdown, MDX and link handling" because they mention links.

### private-project

| Rank | Class | Count | Example (summarized title) |
|---|---|---|---|
| - | Other (no class matched) | 76 (60%) | many domain-specific findings |
| 1 | Signature, review and publish state | 15 | (withheld: private project) |
| 2 | Failure paths | 14 | (withheld: private project) |
| 3 | Dates, numbers and declared limits | 9 | (withheld: private project) |

## Measured vs assumed

No doc in `docs/` defines a simulator or assumed rates. The only definition is the planning prototype at `shipcraft-orchestrator-planejamento/prototipo/js/data.js` (`DEFAULT_CFG`). It labels its numbers as estimates from Shipcraft's history, not measurements. Its logic is in `prototipo/js/sim.js`:

- Each knob is a first-round probability. The GREEN effort multiplies it.
- A second CI or review round fails at half the rate.
- A mechanical-lane item fails CI at 0.4 times the rate.
- Two CI failures, two review change requests or two wrong tests call the PM.

The planning review (`revisao-arquitetura/plano-para-revisao.md`) also assumes a RED-to-main median of 11 min.

| Simulator knob | Assumed | Measured counterpart | shipcraft-public | private-project |
|---|---|---|---|---|
| `reviewFail` (review asks for a change) | 20% | merged PRs not approved on round 1 | 15% | 33% |
| `wrongTest` (GREEN finds a wrong test) | 5% | locks with at least one redo | 29% | 16% |
| `ciFail` (CI fails on round 1) | 25% | items with at least one red CI run | at most 14% of PRs | 15% of merged locks |
| `maxCiRounds` and review cap | 2 | items past 2 rounds | 10 PRs (8%) had 3+ review rounds | 18 PRs (13%) had 3+ review rounds; 69 merged locks (31%) had 3+ CI runs |
| `mechPct` (mechanical lane) | 20% | merged PRs with no lock | 25% | 19% |
| `ciMin` (one CI run) | 12 min | CI run duration p50 | not measured locally (1 local run) | 3.0 min (p90 7.4 min) |
| `redMin` + `greenMin` | 4 + 8 = 12 min | lock RED to close, median | 5 min 8 s | 2 min 9 s |
| Phase sum, RED to merge (red, green, pr, ci, review, merge) | 29 min | lock RED to merge, median | 17 min 5 s | 21 min 20 s |
| RED to main median (planning review) | 11 min | DORA lead time, median | 18 min 43 s | 21 min 37 s |
| `relFail` (release reverted) | 5% | change failure rate | not measured | not measured |
| `specMin`, `pmSolve`, `humanMin`, effort effect | 6 min, 60%, 30 min, assumed | none | not measured | not measured |

What this shows:

- The simulator assumes far fewer wrong tests than the logs show: 5% assumed, against 16% and 29% of locks redone. Part of the gap is the definition, since a redo counts every RED repair, not only one GREEN reported.
- Review is project-dependent. 20% is close to shipcraft-public (15%) but well below private-project (33%).
- CI fails less than assumed in both projects. In private-project, 41% of red runs went green on the same commit, which points to flaky tests rather than code faults.
- The caps of 2 are below what really happens. Both projects have PRs that needed 3 or more review rounds.
- Phase times run faster than assumed, but lead time to main is longer than the 11 min the plan used.

## Limits

- Each run log holds only this machine's runs. Reviews or CI run in other clones are not counted.
- Nothing before 2026-10-27 is in the logs.
- The reports do not record human minutes, tokens or cost (goals G1 and G5).
- They do not say why a redo happened, nor whether a red CI run was flaky or a real fault.
- Change failure rate and rework rate are null in both projects because many shipped locks have no `change_kind`. Shipcraft suggests `report --since 0f93b3387452` for private-project to get them from later merges.
- `--findings` reads only merged PRs and only Blocking headings it can parse. The built-in classes leave most private-project findings in "Other".
- Review rounds come from the run log. The Blocking counts come from GitHub statuses, one per reviewed commit, so the two do not line up one to one.
- Each item unit is a Shipcraft unit (lock or PR), not an orchestrator item. The pilot should count the same way to compare against this baseline.
